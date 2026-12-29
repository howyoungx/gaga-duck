//! What makes it wobble: springs all over the body, and the fingers that pull at them.
//!
//! Three things add up. Where fingers hold, the flesh goes along with them, and rings out when it is let go
//! (`pinches`). The rest of the duck is drawn after it, every part at its own pace: the head stretches and tilts, the
//! body leans, all of it is squashed (`sway`, `squash`); without this a cheek would wobble on a wooden duck. And soft
//! parts lag behind when the duck moves, and swing on when it stops (`nodes`).
//!
//! All springs are solved exactly: they swing the same at 30 and at 144 pictures a second, and no stutter blows them up.
use crate::face::{EYE_H, EYE_W};
use crate::look;
use crate::pose::Pose;
use crate::rig::{Part, Region};
use crate::shape::gradient;
use crate::synth::Ring;
use crate::util::{lerp, part, smooth_inlined as smooth};
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// What it is made of, for people to choose: how fast everything wobbles, what is added to every damping, and how much
/// of the duck takes part in a pull. Sticky rice, jelly, firm rubber.
const STUFF: [(f32, f32, f32); 3] = [(0.80, 0.05, 1.15), (1.0, 0.0, 1.0), (1.25, -0.02, 0.75)];
/// Jelly it is, if nobody chooses.
pub const JELLY: u8 = 1;

/// Swings a second, and how soon it is quiet again: damping 0 swings for ever, 1 not at all.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub hz: f32,
    pub damp: f32,
}

const fn tone(hz: f32, damp: f32) -> Tone {
    Tone { hz, damp }
}

impl Tone {
    /// How fast it has to be sent off, from rest, to swing out by 1.
    fn push(self) -> f32 {
        let z = self.damp.clamp(0.0, 0.98);
        TAU * self.hz * (z / (1.0 - z * z).sqrt() * z.acos()).exp()
    }
}

/// What a time `dt` makes of a damped swing: way and speed afterwards are (a way + b speed) and (c way + d speed).
#[derive(Clone, Copy)]
struct Swing {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
}

impl Swing {
    fn new(t: Tone, dt: f32) -> Swing {
        let w = TAU * t.hz;
        if t.damp < 0.999 {
            let (z, f) = (t.damp * w, w * (1.0 - t.damp * t.damp).sqrt());
            let (s, k) = (f * dt).sin_cos();
            let e = (-z * dt).exp();
            Swing { a: e * (k + s * z / f), b: e * s / f, c: -e * s * w * w / f, d: e * (k - s * z / f) }
        } else {
            let e = (-w * dt).exp();
            Swing { a: e * (1.0 + w * dt), b: e * dt, c: -e * w * w * dt, d: e * (1.0 - w * dt) }
        }
    }
    /// The same for a single number.
    fn turn(self, x: &mut f32, v: &mut f32, goal: f32) {
        let y = *x - goal;
        (*x, *v) = (goal + y * self.a + *v * self.b, y * self.c + *v * self.d);
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Spring {
    pub x: Vec3,
    pub v: Vec3,
}

impl Spring {
    pub fn step(&mut self, goal: Vec3, t: Tone, dt: f32) {
        self.swing(goal, Swing::new(t, dt));
    }
    fn swing(&mut self, goal: Vec3, s: Swing) {
        let y = self.x - goal;
        (self.x, self.v) = (goal + y * s.a + self.v * s.b, y * s.c + self.v * s.d);
    }
    /// How far it swings out, and how fast that is. When hardly anything is left, it stops for good.
    fn quiet(&mut self, goal: Vec3, t: Tone) -> Wide {
        let (x, v) = ((self.x - goal).length_squared(), self.v.length_squared());
        if x < 0.0015 * 0.0015 && v < 0.03 * 0.03 {
            (self.x, self.v) = (goal, Vec3::ZERO);
            return Wide::default();
        }
        Wide::of(x, v, t)
    }
}

/// The way a swing still goes to each side, and the speed it has in the middle: duck units, and those a second.
#[derive(Clone, Copy, Default, Debug)]
struct Wide {
    far: f32,
    fast: f32,
}

impl Wide {
    /// `x` and `v`: where it is just now, and how fast; both squared.
    fn of(x: f32, v: f32, t: Tone) -> Wide {
        let w = TAU * t.hz;
        let far = (x + v / (w * w)).sqrt();
        Wide { far, fast: far * w }
    }
    /// What turns or stretches something moves its far end by `arm` times as much.
    fn or(self, o: Wide, arm: f32) -> Wide {
        Wide { far: self.far.max(o.far * arm), fast: self.fast.max(o.fast * arm) }
    }
}

/// How a part of it feels between fingers. Lengths are duck units.
#[derive(Clone, Copy, Debug)]
pub struct Flesh {
    /// How it rings when it is let go.
    pub tone: Tone,
    /// How far it can be drawn out; how deep a poke goes; how far it jumps out after one.
    pub reach: f32,
    pub dent: f32,
    pub back: f32,
    /// How far around the fingers the flesh comes along: a good deal of the duck, or it would grow a wart.
    pub size: f32,
    /// How much the rest of the duck is drawn after it.
    pub tow: f32,
}

/// Big and heavy parts swing slowly, small and hard ones fast: no two the same, or it would be a piece of rubber.
pub fn flesh(r: Region) -> Flesh {
    let f = |hz, damp, reach, dent, back, size, tow| Flesh { tone: tone(hz, damp), reach, dent, back, size, tow };
    match r {
        Region::CheekL | Region::CheekR => f(3.6, 0.14, 0.38, 0.112, 0.085, 0.82, 0.5),
        Region::Belly => f(2.6, 0.20, 0.42, 0.155, 0.105, 1.38, 1.0),
        Region::Head => f(3.0, 0.24, 0.27, 0.105, 0.068, 1.29, 0.8),
        Region::Butt => f(3.2, 0.13, 0.42, 0.112, 0.120, 1.08, 1.0),
        Region::Back => f(3.0, 0.18, 0.32, 0.095, 0.085, 1.12, 0.8),
        Region::WingL | Region::WingR => f(5.0, 0.22, 0.30, 0.055, 0.045, 0.68, 0.6),
        Region::Beak => f(7.0, 0.35, 0.18, 0.036, 0.030, 0.63, 0.8),
        Region::FootL | Region::FootR => f(4.8, 0.16, 0.30, 0.068, 0.060, 0.60, 0.7),
        Region::Tuft => f(2.8, 0.09, 0.34, 0.100, 0.070, 1.20, 0.45),
    }
}

/// Flesh between fingers is drawn out like dough, blunt and round as the pad of a finger, with a wide soft root. It comes
/// to no point: that looks like a wart. So much of the way only what is near them goes; its root ends so far away from
/// them (duck units, and more by so much of the size of all that goes along); and drawn out that end gets thicker.
const DOUGH: (f32, f32, f32, f32) = (0.70, 0.35, 0.30, 1.0);

/// What a fingertip does by itself, press the flesh in, gather it, rub it around, reaches so far: as far on a belly as on a
/// cheek. A hollow as wide as all that goes along with it would be too flat for the light to show it.
pub const TIP: f32 = 0.34;
/// So much of the wobble after a poke is left to that hollow alone: it jumps out, and in once more. (The rest does all of that
/// side.)
const LEFT: f32 = 0.75;

/// How fast it takes its shape again when nothing leans against it any more.
const SLACK: f32 = 6.0;

/// How far flesh can be drawn that way (`way`: a direction in the duck's axes) from a spot that faces `out`: outwards all
/// of its reach. Along the skin something is always in the way, a beak, an eye, the feet: there it soon gets hard, and
/// the rest of the duck comes along instead.
pub fn room(r: Region, at: Vec3, out: Vec3, way: Vec3) -> f32 {
    let far = flesh(r).reach;
    let (side, up, down) = match r {
        Region::CheekL | Region::CheekR => (0.26, 0.28, 0.30),
        Region::Head => (0.22, 0.22, 0.18),
        Region::Belly | Region::Butt | Region::Back => {
            (far * 0.95, ((look::NECK.y - at.y) * 0.60).clamp(0.10, 0.28), ((at.y - look::ANKLE.y) * 0.55).clamp(0.08, 0.25))
        }
        _ => return far,
    };
    let off = way.dot(out);
    let along = way - out * off;
    // An egg around the spot, longest the way it faces.
    let egg = Vec3::new(off / if off > 0.0 { far } else { far * 0.7 }, along.x.hypot(along.z) / side, along.y / if along.y > 0.0 { up } else { down });
    1.0 / egg.length().max(1e-3)
}

/// Soft parts, by the point they swing around.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Node { Head, Belly, CheekL, CheekR, Butt, Tail, Tuft, WingL, WingR, FootL, FootR, Beak }
pub const NODES: usize = 12;

/// The top of its head, where the tuft grows. Everything that is as high as the duck is measured by it.
pub const SCALP: Vec3 = {
    let (tip, reach) = look::NODES[Node::Tuft as usize];
    Vec3::new(0.0, tip.y - reach * 1.5, 0.0)
};

/// `give`: how much it lags behind the body's own movement. `max`: how far it may swing out. `sag`: how far its weight
/// draws it down when it is turned on its side. `hang`: the same when it hangs in the air, above what holds it.
struct Lag { tone: Tone, give: f32, max: f32, sag: f32, hang: f32 }

const fn lag(hz: f32, damp: f32, give: f32, max: f32, sag: f32, hang: f32) -> Lag {
    Lag { tone: tone(hz, damp), give, max, sag, hang }
}

const LAGS: [Lag; NODES] = [
    lag(3.0, 0.24, 0.50, 0.16, 0.010, 0.02), // Head
    lag(2.6, 0.20, 0.75, 0.17, 0.040, 0.08), // Belly
    lag(3.6, 0.17, 0.90, 0.13, 0.035, 0.04), // CheekL
    lag(3.6, 0.17, 0.90, 0.13, 0.035, 0.04), // CheekR
    lag(3.2, 0.13, 0.70, 0.16, 0.030, 0.09), // Butt
    lag(5.5, 0.15, 1.00, 0.16, 0.020, 0.05), // Tail
    lag(2.8, 0.09, 1.10, 0.22, 0.050, 0.0),  // Tuft
    lag(5.0, 0.28, 0.80, 0.14, 0.0, 0.03),   // WingL
    lag(5.0, 0.28, 0.80, 0.14, 0.0, 0.03),   // WingR
    lag(4.6, 0.20, 0.60, 0.11, 0.0, 0.03),   // FootL
    lag(4.6, 0.20, 0.60, 0.11, 0.0, 0.03),   // FootR
    lag(7.0, 0.35, 0.30, 0.05, 0.0, 0.0),    // Beak
];

/// How far a cheek stands out when it is blown up.
const PUFF: f32 = 0.10;

/// The rest of the duck, slower the bigger it is: skull, trunk, how the head turns, how the body leans, eyes, beak.
const SKULL: Tone = tone(4.0, 0.20);
const TRUNK: Tone = tone(3.8, 0.20);
const TURN: Tone = tone(3.3, 0.22);
const LEAN: Tone = tone(3.0, 0.22);
const SQUASH: Tone = tone(2.8, 0.20);
const EYES: Tone = tone(12.0, 0.70);
const BILL: Tone = tone(8.0, 0.65);
/// Hanging by its own weight, trunk and head get longer by so much.
const HANG: [f32; 2] = [0.12, 0.10];
/// Blown up to a ball: how that wobbles, where its middle is, how big it is.
const BALL: Tone = tone(3.6, 0.30);
const CORE: Vec3 = Vec3::new(0.0, 0.51 * SCALP.y, 0.0);
const ROUND: f32 = 0.435 * SCALP.y;

/// How its flesh is today: happy it is bouncy, sad it is limp, asleep it is like dough.
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pace: f32,
    sticky: f32,
    /// No spring is less damped than this.
    least: f32,
    /// How far everything jumps.
    zest: f32,
    /// How much of the duck takes part in a pull.
    sway: f32,
    /// It lies in bed, under a quilt up to its neck.
    bed: bool,
}

impl Default for Feel {
    fn default() -> Self {
        Feel::of(JELLY, 0.9, false)
    }
}

impl Feel {
    /// `stuff`: 0 sticky rice, 1 jelly, 2 firm rubber. `spirit`: see Mood::spirit; 0.9 is an ordinary day.
    pub fn of(stuff: u8, spirit: f32, asleep: bool) -> Feel {
        let (pace, sticky, sway) = STUFF[stuff.min(2) as usize];
        let (low, high) = (part(0.9, 0.55, spirit), part(0.9, 1.1, spirit));
        let k = if asleep { 0.7 } else { 1.0 };
        Feel {
            pace: pace * k * (1.0 - 0.2 * low),
            sticky: sticky + 0.18 * low - 0.03 * high,
            least: if asleep { 0.5 } else { 0.05 },
            zest: k * (1.0 - 0.1 * low + 0.1 * high),
            sway,
            bed: false,
        }
    }
    /// The same, and so much firmer: 1 is the whole way from jelly to rubber, -1 the way to sticky rice.
    pub fn firmer(self, by: f32) -> Feel {
        let (pace, sticky, sway) = STUFF[if by < 0.0 { 0 } else { 2 }];
        let by = by.abs().min(1.0);
        Feel { pace: self.pace * lerp(1.0, pace, by), sticky: self.sticky + by * sticky, sway: self.sway * lerp(1.0, sway, by), ..self }
    }
    /// The same in bed: the pillow holds its head, and the quilt is heavy. Pulled at, all of it hardly comes along.
    pub fn in_bed(self) -> Feel {
        Feel { sway: self.sway * 0.2, bed: true, ..self }
    }
    /// How much of its reach is left to a region.
    pub fn reach(&self, r: Region) -> f32 {
        if self.bed && hub(r).y < look::NECK.y { 0.35 } else { 1.0 }
    }
    fn tone(&self, t: Tone) -> Tone {
        tone(t.hz * self.pace, (t.damp + self.sticky).max(self.least))
    }
}

/// A pulled spot. While `held` it goes where the fingers go; let go, it rings out.
#[derive(Clone, Copy, Debug)]
pub struct Pinch {
    pub region: Region,
    /// The spot, on the duck at rest, and its outward direction there.
    pub at: Vec3,
    pub out: Vec3,
    /// How far the spot is from where it rests, dent included.
    pub pull: Spring,
    /// How far it can be drawn the way it is drawn (see `room`), and how much of that it is: 0 to 1. And how much of that the
    /// fingers have gone, wherever the duck has moved under them: 0 as long as they rub.
    pub reach: f32,
    pub far: f32,
    pub led: f32,
    /// What the rest of the duck feels of it: let go, the news takes a moment to get around.
    tow: Vec3,
    /// How deep the fingertips are pressed in. Let go, what they have left behind swings: below 0 it stands out.
    pub dent: f32,
    dent_v: f32,
    /// Flesh gathered between the fingers, 0 to 1.
    grip: f32,
    /// Turned around by rubbing, in radians.
    pub twist: f32,
    twist_v: f32,
    pub held: bool,
    /// Let go, the wave runs out from the spot into the flesh around it: 0 not yet, 1 all of the way.
    loose: f32,
    /// The whole duck hangs on it: then it does not lean towards the fingers any more.
    pub lifted: bool,
    /// Where the spot, were it not drawn out, is seen from the fingers it hangs on (duck units, y up). Said anew in every
    /// step.
    pub hangs: Option<Vec2>,
    /// Rubbed, or pressed for a while: let go, it comes back slowly, like dough.
    pub dough: bool,
}

impl Pinch {
    /// How far it is drawn out of its place, without the dent.
    pub fn drawn(&self) -> Vec3 {
        self.pull.x + self.out * self.dent
    }
    /// How much of a dent there is where it is held: what is drawn out has none.
    fn pressed(&self) -> f32 {
        1.0 - smooth(0.28, 0.68, self.led)
    }
    fn step(&mut self, feel: &Feel, dt: f32) {
        let f = flesh(self.region);
        let grip = if self.held {
            // Drawn out, there is no dent any more, and none where all of its weight hangs. (Fingers that keep still leave one,
            // also in a sleeper that turns its head under them.)
            let deep = if self.lifted { 0.0 } else { f.dent * self.pressed() };
            Swing::new(tone(9.0, 0.6), dt).turn(&mut self.dent, &mut self.dent_v, if self.dough { deep * 0.6 } else { deep });
            (1.0, 22.0)
        } else {
            let ring = Swing::new(if self.dough { tone(0.8, 1.0) } else { feel.tone(f.tone) }, dt);
            self.pull.swing(Vec3::ZERO, ring);
            ring.turn(&mut self.twist, &mut self.twist_v, 0.0);
            self.loose += (1.0 - self.loose) * (1.0 - (-dt / 0.05).exp());
            // What the fingertips have left behind goes along with that, or fills up when it was drawn out.
            let goal = -self.pull.x.dot(self.out) * LEFT * self.pressed();
            self.dent = goal + (self.dent - goal) * (-dt / if self.dough { 0.25 } else { 0.04 }).exp();
            (0.0, 45.0)
        };
        self.grip += (grip.0 - self.grip) * (1.0 - (-dt * grip.1).exp());
    }
}

/// Let go, it does not only swing back, it snaps: with so much of the speed it would have half way.
const SNAP: f32 = 0.75;

/// Pulled by a limb, the flesh around its joint goes so much of the way.
const JOINT: f32 = 0.28;

/// So many pulled spots at a time; they ring out in a second.
const PINCHES: usize = 4;

#[derive(Clone, Copy, Debug, Default)]
struct Sway {
    /// How head and trunk are drawn out: along x, y, z, and askew.
    skull: [Spring; 2],
    trunk: [Spring; 2],
    /// Head: turned, and moved off its neck. Body: leaning, and moved off its feet.
    turn: Spring,
    shift: Spring,
    lean: Spring,
    hips: Spring,
}

#[derive(Clone, Debug)]
pub struct Soft {
    pub nodes: [Spring; NODES],
    /// Extra height of the whole duck: 0 as posed.
    pub squash: f32,
    squash_v: f32,
    pub pinches: Vec<Pinch>,
    /// A steady push that keeps a soft part out of its place: a cheek against a pillow. It counts as no movement.
    /// Whoever pushes says so in every step; left alone it fades.
    pub lean: [Vec3; NODES],
    pub feel: Feel,
    /// Air, 0 to 1 and a little more: in its cheeks; and all over, until it is a ball. An act says so anew in every step.
    pub puff: f32,
    pub ball: f32,
    /// It hangs in the air: which way the fingers are (on the stage), and how hard it draws at them: 1 by its weight
    /// alone, more when the hand goes up, below 0 when it flies towards them. Also said anew in every step.
    pub hang: Option<(Vec3, f32)>,
    /// How crooked its beak is: 1 up on the right of the picture and down on the left. Also said anew in every step.
    pub wry: f32,
    /// Nothing is under its feet, 0 to 1.
    air: f32,
    /// What its beak does by itself just now.
    lips: f32,
    /// The cheeks as they were in the last step; how round it is, and how fast that changes.
    full: f32,
    round: f32,
    round_v: f32,
    sway: Sway,
    /// Eyes and corners of the beak (right, left; right, left): where they sit, and how far the flesh has carried them.
    marks: [(Vec3, Spring); 4],
    /// Where the eyes look when nothing is wrong.
    gaze: [Vec3; 2],
    /// Where each node's anchor was in the last step, and how fast it went.
    last: [Option<(Vec3, Vec3)>; NODES],
    /// How the whole duck is turned on the stage.
    turned: Quat,
    /// How the curl on its head is turned about the upright, to show us its broad side (see `Rig::face`). Said anew in every step.
    pub curl: f32,
    /// How far the pose has it hang its tip.
    limp: f32,
    /// See `stirred`.
    stir: f32,
    /// The widest of all swings, but for those of the pinches; and the fastest.
    wide: Wide,
}

impl Default for Soft {
    fn default() -> Self {
        let on = |x: f32, y: f32| {
            // From the front onto the skin.
            let mut p = Vec3::new(x, y, 1.6);
            for _ in 0..60 {
                p.z -= look::skin(p).max(0.0);
            }
            (p, Spring::default())
        };
        let ([x, y], c) = (look::EYE, look::BEAK_HALF);
        let marks = [on(x, y), on(-x, y), on(c, look::JAW.y), on(-c, look::JAW.y)];
        Soft {
            nodes: [Spring::default(); NODES],
            squash: 0.0,
            squash_v: 0.0,
            pinches: Vec::with_capacity(PINCHES),
            lean: [Vec3::ZERO; NODES],
            feel: Feel::default(),
            puff: 0.0,
            ball: 0.0,
            hang: None,
            wry: 0.0,
            air: 0.0,
            lips: 0.0,
            full: 0.0,
            round: 0.0,
            round_v: 0.0,
            sway: Sway::default(),
            marks,
            gaze: [gradient(&look::skin, marks[0].0), gradient(&look::skin, marks[1].0)],
            last: [None; NODES],
            turned: Quat::IDENTITY,
            curl: 0.0,
            limp: 0.0,
            stir: 0.0,
            wide: Wide::default(),
        }
    }
}

/// A turn around an axis, as a pose counts it: nod (up +), turn, tilt.
fn nod(w: Vec3) -> Vec3 {
    Vec3::new(-w.x, w.y, w.z)
}

/// Where one spring draws at another a long step has to be cut into slices, or it would swing otherwise at 30 pictures a
/// second than at 144.
fn slices(dt: f32) -> impl Iterator<Item = f32> {
    let n = (dt * 125.0).ceil().max(1.0);
    std::iter::repeat_n(dt / n, n as usize)
}

/// The same way as a quaternion.
fn turn_of(v: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, v.y, -v.x, v.z)
}

/// Drawn out along `g`, thinner across it, so that it keeps its volume: x, y, z, and askew.
fn strain(g: Vec3, much: f32) -> [Vec3; 2] {
    let l = g.length();
    if l < 1e-5 {
        return [Vec3::ZERO; 2];
    }
    let u = g / l;
    [(u * u * 1.5 - Vec3::splat(0.5)) * (much * l), Vec3::new(u.y * u.z, u.x * u.z, u.x * u.y) * (1.5 * much * l)]
}

fn strained(s: &[Spring; 2]) -> Mat3 {
    let (a, b) = (s[0].x, s[1].x);
    Mat3::from_cols(Vec3::new(a.x, b.z, b.y), Vec3::new(b.z, a.y, b.x), Vec3::new(b.y, b.x, a.z))
}

impl Soft {
    /// A shove to one soft part, in duck units per second (1.0 is a friendly poke, 4.0 a big one).
    pub fn kick(&mut self, n: Node, v: Vec3) {
        self.nodes[n as usize].v += v;
    }
    /// Squashes (-) or stretches (+) the whole duck and lets it wobble: 1.5 a hop, 4 a fall.
    pub fn bounce(&mut self, v: f32) {
        self.squash_v += v * self.feel.zest;
    }
    /// All soft parts at once, each a little differently: the wave after a good pull.
    pub fn shake(&mut self, v: Vec3) {
        for (n, k) in self.nodes.iter_mut().zip([0.7, 1.0, 0.9, 0.9, 0.8, 0.9, 1.2, 0.7, 0.7, 0.3, 0.3, 0.2]) {
            n.v += v * k;
        }
    }
    /// It runs into something (`to`: that way on the stage, 1 long is as hard as can be): flat on that side, then it
    /// springs off and rings, as told.
    pub fn slam(&mut self, to: Vec3) -> Ring {
        let hard = to.length();
        let flat = strain(self.turned.inverse() * to, -0.55 * self.feel.zest);
        for (s, t) in [(&mut self.sway.trunk, TRUNK), (&mut self.sway.skull, SKULL)] {
            let push = self.feel.tone(t).push();
            for (s, f) in s.iter_mut().zip(flat) {
                // Half of it is there at once: the edge does not wait.
                s.x += f * 0.35;
                s.v += f * (0.65 * push);
            }
        }
        self.squash_v += to.y * 1.5;
        self.shake(to * (2.0 + 2.5 * hard));
        let t = self.feel.tone(TRUNK);
        Ring { hz: t.hz, damp: t.damp, snap: 0.0 }
    }

    /// Fingers take hold of a spot. It gives way at once: more than half of the dent is there before they move.
    pub fn grab(&mut self, region: Region, at: Vec3, out: Vec3) {
        self.let_go(Vec3::ZERO);
        if self.pinches.len() >= PINCHES {
            // The quietest makes room.
            let loud = |p: &Pinch| p.pull.x.length() + p.pull.v.length() * 0.05;
            if let Some(i) = (0..self.pinches.len()).min_by(|&a, &b| loud(&self.pinches[a]).total_cmp(&loud(&self.pinches[b]))) {
                self.pinches.swap_remove(i);
            }
        }
        let dent = flesh(region).dent * 0.6;
        self.pinches.push(Pinch {
            region,
            at,
            out,
            pull: Spring { x: -out * dent, v: Vec3::ZERO },
            reach: flesh(region).reach,
            far: 0.0,
            led: 0.0,
            tow: Vec3::ZERO,
            dent,
            dent_v: 0.0,
            grip: 0.35,
            twist: 0.0,
            twist_v: 0.0,
            held: true,
            loose: 0.0,
            lifted: false,
            hangs: None,
            dough: false,
        });
    }
    pub fn held(&mut self) -> Option<&mut Pinch> {
        self.pinches.iter_mut().find(|p| p.held)
    }
    /// Is it held by a wing, a foot or the curl on its head? These hang on the body, and fingers may draw them across it.
    pub fn limb(&self) -> bool {
        self.pinches.iter().any(|p| p.held && p.region != Region::Beak && limb(p).is_some())
    }
    /// Do fingers draw at this wing or foot, or does it still swing after them?
    pub fn draws(&self, part: Part) -> bool {
        self.pinches.iter().any(|p| limb(p).is_some_and(|l| l.0 == part))
    }
    /// Do fingers push its flesh about, or does that still swing after them? 1; and 0 when that is over for a while. (Its trunk
    /// does not count when it hangs from them, nor in its bed.) What depends on it comes and goes little by little.
    pub fn stirred(&self) -> f32 {
        smooth(0.0, 1.0, self.stir)
    }
    /// Fingers open; `v` is how fast they went. Returns how far it was drawn out, 0 to 1.
    pub fn let_go(&mut self, v: Vec3) -> f32 {
        let feel = self.feel;
        let Some(p) = self.held() else { return 0.0 };
        let f = flesh(p.region);
        p.held = false;
        p.pull.v = if p.dough { Vec3::ZERO } else { v - p.drawn() * (SNAP * TAU * f.tone.hz) + p.out * (f.back * p.dent / f.dent * feel.zest * feel.tone(f.tone).push()) };
        p.dent_v = 0.0;
        p.far
    }
    /// How the flesh rings that was let go last, in the mood it is in: its sound counts the same wobbles.
    pub fn ring(&self) -> Option<Ring> {
        let p = self.pinches.last()?;
        let t = self.feel.tone(flesh(p.region).tone);
        // What is seen is not this spring alone. The trunk goes along with its belly, and that a little slower; the skull goes
        // along with its skin, a leg with its foot, and they turn back sooner. But drawn to the side a head nods over there,
        // and that takes longer.
        let (pace, push) = match p.region {
            Region::Belly => (0.97, 1.0),
            Region::Head => {
                let side = smooth(0.4, 0.9, p.pull.x.x.hypot(p.pull.x.z) / p.pull.x.length().max(1e-6));
                (lerp(1.0, 0.92, side), lerp(1.9, 0.5, side))
            }
            Region::FootL | Region::FootR => (1.02, 1.4),
            _ => (1.0, 1.0),
        };
        Some(Ring::of(t.hz * pace, t.damp, p.pull.x, p.pull.v * push))
    }
    /// It is full of air: whoever takes hold of it now lets it out.
    pub fn puffed(&self) -> bool {
        self.full > 0.5 || self.round > 0.5
    }
    /// Pictures a second that show all this well; 0: nothing moves any more. `unit`: pixels per duck unit, on a screen
    /// of the usual fineness.
    pub fn pace(&self, unit: f32) -> f32 {
        let mut all = self.wide;
        for p in &self.pinches {
            if p.held {
                return 60.0;
            }
            let t = if p.dough { tone(0.8, 1.0) } else { self.feel.tone(flesh(p.region).tone) };
            all = all.or(Wide::of(p.pull.x.length_squared(), p.pull.v.length_squared(), t), 1.0);
            all = all.or(Wide::of(p.twist * p.twist, p.twist_v * p.twist_v, t), 0.2);
        }
        // The last trembling is too small to be seen. Before that, each swing to and fro takes five pictures at least.
        if all.far * unit < 1.0 { 0.0 } else { crate::pace::of(all.fast * unit).max(all.fast / all.far * (5.0 / TAU)).min(crate::pace::QUICK) }
    }

    /// Moves the springs of the whole duck on, and puts their swing into the pose. Before `step`.
    pub fn sway(&mut self, pose: &mut Pose, dt: f32) {
        self.turned = Quat::from_euler(EulerRot::YXZ, pose.yaw, -pose.pitch, pose.roll);
        self.limp = pose.tuft.length();
        let hang = self.hang.take();
        for dt in slices(dt) {
            self.follow(hang, pose, dt);
        }
        let s = &self.sway;
        pose.head += nod(s.turn.x);
        pose.crane += s.shift.x;
        pose.lean += nod(s.lean.x);
        pose.hips += s.hips.x;
    }
    /// The whole duck goes after what the fingers do to a spot of it, and after its own weight.
    fn follow(&mut self, hang: Option<(Vec3, f32)>, pose: &Pose, dt: f32) {
        let held = hang.is_none() && self.pinches.iter().any(|p| p.held);
        let (mut skull, mut trunk) = ([Vec3::ZERO; 2], [Vec3::ZERO; 2]);
        let (mut turn, mut shift, mut lean, mut hips, mut squash) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0.0);
        self.air += (if hang.is_some() { 1.0 } else { 0.0 } - self.air) * (1.0 - (-dt / 0.05).exp());
        if self.air < 0.002 {
            self.air = 0.0;
        }
        if let Some((way, hard)) = hang {
            // Its own weight draws all of it out towards the fingers, each piece as it is turned.
            let body = self.turned * turn_of(pose.lean);
            for (sum, on, much) in [(&mut trunk, body, HANG[0]), (&mut skull, body * turn_of(pose.head), HANG[1])] {
                *sum = strain(on.inverse() * way, much * hard);
            }
        }
        for p in self.pinches.iter_mut().filter(|p| !(p.held && p.lifted)) {
            if p.held {
                p.tow = p.pull.x;
            } else {
                p.tow *= (-dt / 0.03).exp();
            }
            let f = flesh(p.region);
            let g = (p.tow / p.reach).clamp_length_max(1.2) * (f.tow * self.feel.sway);
            let own = matches!(p.region, Region::Head | Region::CheekL | Region::CheekR | Region::Beak | Region::Tuft);
            let h = if own { 1.0 } else { 0.0 };
            // Drawn out it gets longer that way; pressed in, shorter.
            let sign = (g.dot(p.out) / g.length().max(1e-5) * 2.5 + 1.5).clamp(-1.0, 1.0);
            for (sum, more) in [(&mut skull, strain(g, 0.11 * h * sign)), (&mut trunk, strain(g, (0.10 - 0.07 * h) * sign))] {
                sum[0] += more[0];
                sum[1] += more[1];
            }
            // Pressed on its head it does not nod: it gets shorter as a whole, or its chin would fold over its belly.
            let press = if p.region == Region::Head { smooth(0.0, 0.3, -g.y) } else { 0.0 };
            turn += (p.at - look::NECK + Vec3::Y * 0.35).cross(g) * (0.20 * h * (1.0 - press));
            shift += Vec3::new(g.x, g.y.max(0.0), g.z) * (0.06 * h);
            squash += if g.y < 0.0 { g.y * (0.11 + 0.06 * press) } else { g.y * 0.05 };
            if !p.lifted {
                lean += (p.at - look::HIP).cross(g) * 0.115;
                // A belly takes the body along over its feet, like a pudding; but it does not sink onto them.
                let k = 0.14 - 0.11 * h;
                hips += g * Vec3::new(k, if g.y < 0.0 { 0.01 } else { 0.07 - 0.04 * h }, k);
            }
        }
        // While it is held it follows softly; let go or lifted, it rings.
        let t = |t: Tone| if held { tone(t.hz, 0.55) } else { self.feel.tone(t) };
        let (a, b, c, d) = (Swing::new(t(SKULL), dt), Swing::new(t(TRUNK), dt), Swing::new(t(TURN), dt), Swing::new(t(LEAN), dt));
        let s = &mut self.sway;
        let ([s0, s1], [t0, t1]) = (&mut s.skull, &mut s.trunk);
        let mut wide = Wide::default();
        // Last: how far the duck reaches from the point that this turns or stretches it around.
        for (spring, goal, swing, tone, arm) in [
            (s0, skull[0], a, SKULL, 0.7), (s1, skull[1], a, SKULL, 0.7), (t0, trunk[0], b, TRUNK, 0.7), (t1, trunk[1], b, TRUNK, 0.7),
            (&mut s.turn, turn, c, TURN, 1.1), (&mut s.shift, shift, c, TURN, 1.0), (&mut s.lean, lean, d, LEAN, 1.7), (&mut s.hips, hips, d, LEAN, 1.0),
        ] {
            spring.swing(goal, swing);
            wide = wide.or(spring.quiet(goal, tone), arm);
        }
        Swing::new(t(SQUASH), dt).turn(&mut self.squash, &mut self.squash_v, squash);
        if (self.squash - squash).abs() < 0.001 && self.squash_v.abs() < 0.02 {
            (self.squash, self.squash_v) = (squash, 0.0);
        } else {
            // It is the top of its head that goes furthest.
            wide = wide.or(Wide::of((self.squash - squash).powi(2), self.squash_v * self.squash_v, SQUASH), SCALP.y);
        }
        self.squash = self.squash.clamp(-0.42, 0.40);
        self.wide = wide;
    }

    /// Something lies against it and presses it so far to that side: told before every step, it stays just there, however
    /// long the steps are.
    pub fn lies(&mut self, n: Node, by: Vec3, dt: f32) {
        self.lean[n as usize] = by * (dt * SLACK).exp();
    }

    /// `anchors`: where each node would be on a stiff duck, now (on the stage). `moved`: how far the duck itself went
    /// over the desktop (duck units, y up).
    pub fn step(&mut self, dt: f32, anchors: &[Vec3; NODES], moved: Vec3) {
        if dt < 1e-5 {
            return;
        }
        self.lean = self.lean.map(|l| if l.length_squared() < 1e-6 { Vec3::ZERO } else { l * (-dt * SLACK).exp() });
        let feel = self.feel;
        let held = self.pinches.iter().find(|p| p.held).map(|p| p.region);
        self.full = std::mem::take(&mut self.puff);
        let ball = std::mem::take(&mut self.ball);
        Swing::new(feel.tone(BALL), dt).turn(&mut self.round, &mut self.round_v, ball);
        if (self.round - ball).abs() < 0.002 && self.round_v.abs() < 0.04 {
            (self.round, self.round_v) = (ball, 0.0);
        } else {
            self.wide = self.wide.or(Wide::of((self.round - ball).powi(2), self.round_v * self.round_v, BALL), ROUND);
        }
        // Turned over, everything soft hangs the other way.
        let over = self.turned * Vec3::Y - Vec3::Y;
        // In the air nothing holds it up from below any more: the further down from the fingers, the more it sags.
        let top = held.map_or(0.0, |r| anchors[own(r)].y);
        let lips = std::mem::take(&mut self.wry);
        self.lips += (lips - self.lips) * (1.0 - (-dt / 0.03).exp());
        for i in 0..NODES {
            let l = &LAGS[i];
            // The flesh in the hand does not swing by itself.
            let calm = held.is_some_and(|r| own(r) == i);
            let t = if calm { tone(7.0, 1.0) } else { feel.tone(l.tone) };
            let mut speed = Vec3::ZERO;
            let s = &mut self.nodes[i];
            if let Some((p, v)) = self.last[i] {
                let d = anchors[i] - p + moved;
                // A jump across the desktop is no movement.
                if d.length() < 1.2 {
                    // When the anchor changes its speed, the soft part feels a shove the other way.
                    speed = d / dt;
                    s.v -= (speed - v).clamp_length_max(14.0) * if calm { 0.0 } else { l.give };
                }
            }
            self.last[i] = Some((anchors[i], speed));
            // It never swings out further than its flesh allows, however hard it is shaken.
            let (mut sag, w) = (over * l.sag, TAU * t.hz);
            sag.y -= l.hang * self.air * smooth(0.1, 0.9, top - anchors[i].y);
            if let Some(side) = [(Node::CheekL, 1.0), (Node::CheekR, -1.0)].iter().find(|n| n.0 as usize == i).map(|n| n.1) {
                sag += self.turned * Vec3::new(side * 0.8, 0.05, 0.6) * (PUFF * self.full);
            }
            let far = ((s.x - sag).length_squared() + s.v.length_squared() / (w * w)).sqrt();
            if far > l.max {
                (s.x, s.v) = (sag + (s.x - sag) * (l.max / far), s.v * (l.max / far));
            }
            s.step(sag, t, dt);
            self.wide = self.wide.or(s.quiet(sag, t), 1.0);
        }
        for dt in slices(dt) {
            for p in &mut self.pinches {
                p.step(&feel, dt);
            }
            // The features are carried along, a moment late.
            let (eyes, bill) = (Swing::new(EYES, dt), Swing::new(BILL, dt));
            for i in 0..4 {
                let goal = self.goal(i);
                self.marks[i].1.swing(goal, if i < 2 { eyes } else { bill });
            }
        }
        self.pinches.retain_mut(|p| {
            p.held || {
                p.pull.quiet(Vec3::ZERO, flesh(p.region).tone);
                p.pull.x != Vec3::ZERO || p.twist.abs() > 0.004
            }
        });
        let arm = |p: &Pinch| matches!(p.region, Region::WingL | Region::WingR | Region::FootL | Region::FootR);
        let stirs = self.pinches.iter().any(|p| arm(p) || !(p.lifted || feel.bed));
        self.stir = (self.stir + if stirs { dt / 0.07 } else { -dt / 0.4 }).clamp(0.0, 1.0);
        for i in 0..4 {
            let goal = self.goal(i);
            self.wide = self.wide.or(self.marks[i].1.quiet(goal, if i < 2 { EYES } else { BILL }), 1.0);
        }
    }

    /// Where the pinches draw an eye or a corner of the beak.
    fn goal(&self, i: usize) -> Vec3 {
        if i < 2 {
            return self.taken(i);
        }
        // A beak is no rubber: it goes as a whole, it is never squeezed to a knob nor drawn out to a plank, and hardly tilted.
        let (l, r) = (self.taken(2), self.taken(3));
        let (all, half) = ((l + r) * 0.5, (l - r) * 0.5);
        let most = |v: f32, most: f32| most * (v / most).tanh();
        let wide = if half.x < 0.0 { 0.28 } else { 0.22 };
        let half = Vec3::new(most(half.x, wide * look::BEAK_HALF), most(half.y, 0.07), most(half.z, 0.05));
        let lips = if i == 2 { 0.042 } else { -0.050 } * self.lips;
        (if i == 2 { all + half } else { all - half }) + Vec3::Y * lips
    }
    /// How far the flesh takes it along.
    fn taken(&self, i: usize) -> Vec3 {
        self.pinches.iter().filter(|p| limb(p).is_none()).map(|p| self.lump(p).give(self.marks[i].0) * 0.9).sum()
    }
    /// How much of the way of a pinch it goes along.
    fn carried(&self, i: usize, p: &Pinch) -> f32 {
        if limb(p).is_some() { 0.0 } else { self.lump(p).give(self.marks[i].0).length() / p.pull.x.length().max(1e-3) }
    }

    /// The flesh around a held spot. When the whole duck hangs on it, all of that side goes along and ends in the fingers
    /// like a drop: a lump on it would stand out over its forehead.
    fn lump(&self, p: &Pinch) -> Lump {
        let (f, hangs) = (flesh(p.region), if p.lifted { self.air } else { 0.0 });
        let size = f.size.max(lerp(f.size, 1.28, hangs));
        // A hollow that is deeper has walls that fold: the rest of the way all of that side gives way.
        let deep = p.dent.min(TIP * 0.33);
        let l = Lump::new(p.region, p.at, p.out, p.pull.x + p.out * deep, size, p.loose, self.feel.bed);
        // Let go, that goes back first: what swings on is all of that side.
        let left = (1.0 - p.loose) * (1.0 - hangs);
        Lump { press: p.out * (-deep / level(l.ends, p.at.y).max(0.5)), ..l }.dough(size, left)
    }

    /// Where fingertips are pressed into the skin, or where that still swings: the middle on the duck at rest, which way is out
    /// there, and how deep it is: 1 as deep as a finger gets, below 0 it stands out.
    pub fn pits(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> + '_ {
        self.pinches.iter().filter(|p| p.dent != 0.0 && limb(p).is_none()).map(|p| (p.at, p.out, p.dent / flesh(p.region).dent))
    }

    /// A belly that is drawn about takes the feet along a little. Drawn down it would hide them: they slip out to both
    /// sides in front of it, as if it sat down.
    fn aside(&self, p: &Pinch, side: f32) -> Pull {
        if self.air > 0.0 || hub(p.region).y > look::NECK.y {
            return Pull::Whole(Vec3::ZERO);
        }
        let root = Vec3::new(side * look::ANKLE.x, look::ANKLE.y, look::ANKLE.z);
        let d = self.lump(p).give(root + Vec3::new(0.0, 0.10, 0.25)) * 0.5;
        let down = smooth(0.02, 0.30, -p.pull.x.y) * smooth(-0.2, 0.3, p.at.z);
        let turn = Mat3::from_euler(EulerRot::YXZ, side * 0.45 * down, -0.15 * down, 0.0);
        Pull::Limb { root, turn, shift: Vec3::new(d.x + side * 0.18 * down, 0.0, d.z.max(0.0) * 0.5 + 0.34 * down), leg: (0.0, 0.0) }
    }

    /// How far each foot has slipped from where it stood: its shadow goes with it.
    pub fn slipped(&self) -> [Vec3; 2] {
        [1.0, -1.0].map(|side| {
            let sole = Vec3::new(side * look::ANKLE.x, 0.0, 0.27);
            let others = self.pinches.iter().filter(|p| !matches!(p.region, Region::FootL | Region::FootR));
            // (Its toes come up a little: seen from here it lies close under them all the same.)
            others.map(|p| self.aside(p, side).give(sole)).sum::<Vec3>() * Vec3::new(1.0, 0.0, 0.6)
        })
    }

    /// How much the curl on its head is in the hand of fingers, or still swings after them: 0 to 1. Then it does not hang its tip.
    pub fn tug(&self) -> f32 {
        let own = self.pinches.iter().filter(|p| p.region == Region::Tuft);
        let (drawn, fast) = own.fold((Vec3::ZERO, Vec3::ZERO), |s, p| (s.0 + p.drawn(), s.1 + p.pull.v));
        smooth(0.0, 0.08, drawn.length().hypot(fast.length() / (TAU * flesh(Region::Tuft).tone.hz)))
    }
    /// How much of its own swing bends the stalk of the curl as a whole: all of it when that lifts it, or its foot would come off
    /// the skin, and when it swings far, or its stalk would get as thin as a thread. (What only sways it a little, as when the
    /// duck looks about, just shifts it, and so does all when it hangs.)
    pub fn bends(&self) -> f32 {
        let far = self.turned.inverse() * (self.nodes[Node::Tuft as usize].x + self.lean[Node::Tuft as usize]);
        let own = smooth(0.010, 0.022, far.y).max(smooth(0.07, 0.11, far.length()));
        self.tug().max(own * smooth(0.20, 0.05, self.limp))
    }
    /// The curl on its head, if fingers draw at it or if it swings.
    fn stalk(&self) -> Option<Stalk> {
        let own = || self.pinches.iter().filter(|p| p.region == Region::Tuft);
        let (last, bends) = (own().max_by_key(|p| p.held), self.bends());
        if last.is_none() && bends == 0.0 {
            return None;
        }
        // It is one stalk, however often it was pulled: it goes by the last hold. Its own swing is told on the stage.
        let far = self.nodes[Node::Tuft as usize].x + self.lean[Node::Tuft as usize];
        let pull = own().map(|p| p.pull.x).sum::<Vec3>() * (1.0 - JOINT) + self.turned.inverse() * far * (0.8 * bends);
        Some(Stalk::new(last.map_or(look::CURL[6].0, |p| p.at), pull, self.curl))
    }

    /// How trunk and head are drawn out of shape.
    pub fn stretch(&self) -> (Affine3A, Affine3A) {
        let about = |o: Vec3, s: &[Spring; 2]| Affine3A::from_mat3_translation(Mat3::IDENTITY + strained(s), -(strained(s) * o));
        (about(look::HIP, &self.sway.trunk), about(look::NECK, &self.sway.skull))
    }
    /// How little is under its feet: 0 it stands, 1 they hang from its body.
    pub fn air(&self) -> f32 {
        self.air
    }

    /// What the fingers do to one piece of the duck just now. Asked once for a piece, then for each of its corners.
    pub fn on(&self, part: Part) -> Touched {
        let stalk = if part == Part::Tuft { self.stalk() } else { None };
        let mut o = Touched { pulls: [Pull::Whole(Vec3::ZERO); PINCHES], n: 0, stalk, face: None, ball: Ball::None };
        if self.round != 0.0 {
            // What sits on the skin goes out with it; the feet stand.
            let along = |p: Vec3| Ball::Along(bloat(p, 0.0) * self.round);
            o.ball = match part {
                Part::Skin => Ball::Skin(self.round),
                Part::BeakTop | Part::BeakLow => along((self.marks[2].0 + self.marks[3].0) * 0.5),
                Part::WingL => along(look::SHOULDER),
                Part::WingR => along(mirror(look::SHOULDER)),
                Part::Tuft => along(SCALP),
                Part::FootL | Part::FootR => Ball::None,
            };
        }
        let mut bill = None;
        for p in &self.pinches {
            let f = flesh(p.region);
            let pull = match (part, limb(p)) {
                // The limb itself. (The curl: see `Stalk`. It stands on the skin, and goes along with that.)
                (Part::BeakTop | Part::BeakLow, Some((Part::BeakTop, root))) => Pull::limb(root, p),
                (_, Some((own, root))) if own == part && own != Part::Tuft => Pull::limb(root, p),
                (Part::Tuft, Some((own, _))) if own != Part::Tuft => continue,
                // The flesh around its joint.
                (Part::BeakTop | Part::BeakLow | Part::WingL | Part::WingR | Part::FootL | Part::FootR, Some(_)) => continue,
                (_, Some((own, root))) => {
                    if own == Part::BeakTop {
                        bill = Some(Pull::limb(root, p));
                    }
                    let much = if own == Part::BeakTop { 0.45 } else { JOINT };
                    let mut way = p.pull.x;
                    if matches!(own, Part::FootL | Part::FootR) {
                        // Drawn up it goes in front of the belly: it does not shove that up.
                        way.y = way.y.min(0.0);
                    }
                    Pull::Lump(Lump::new(p.region, root, p.out, way * much, f.size, p.loose, self.feel.bed))
                }
                // Limbs near pulled flesh come along whole; the feet stand where they stand. The beak: see `Face`.
                (Part::WingL, None) => Pull::Whole(self.lump(p).give(look::SHOULDER)),
                (Part::WingR, None) => Pull::Whole(self.lump(p).give(mirror(look::SHOULDER))),
                (Part::BeakTop | Part::BeakLow, None) => continue,
                (Part::FootL, None) => self.aside(p, 1.0),
                (Part::FootR, None) => self.aside(p, -1.0),
                (_, None) => {
                    // Fingertips gather the skin; drawn out it is smooth again.
                    let grip = p.grip * 0.34 * (1.0 - smooth(0.1, 0.6, p.far));
                    Pull::Lump(Lump { grip, twist: p.out * p.twist, ..self.lump(p) })
                }
            };
            o.pulls[o.n] = pull;
            o.n += 1;
        }
        let moved = o.n > 0 || self.marks.iter().any(|m| m.1.x != Vec3::ZERO) || self.sway.skull[0].x != Vec3::ZERO;
        if moved && matches!(part, Part::Skin | Part::BeakTop | Part::BeakLow) {
            let marks = std::array::from_fn(|i| {
                let (at, s) = self.marks[i];
                // Held by the eye itself, it is not late.
                let own = self.pinches.iter().filter(|p| p.held).map(|p| self.carried(i, p)).fold(0.0, f32::max);
                let shift = s.x.lerp(self.goal(i), smooth(0.6, 1.0, own));
                let more = shift - o.flesh(at);
                (at, shift, if i < 2 { more.reject_from_normalized(self.gaze[i]) } else { more })
            });
            o.face = Some(Face { marks, gaze: self.gaze, skull: strained(&self.sway.skull), bill, horn: part != Part::Skin });
        }
        o
    }
}

/// The soft part that a hand on this region holds.
fn own(r: Region) -> usize {
    (match r {
        Region::Head => Node::Head,
        Region::CheekL => Node::CheekL,
        Region::CheekR => Node::CheekR,
        Region::Belly => Node::Belly,
        Region::Back | Region::Butt => Node::Butt,
        Region::WingL => Node::WingL,
        Region::WingR => Node::WingR,
        Region::Beak => Node::Beak,
        Region::FootL => Node::FootL,
        Region::FootR => Node::FootR,
        Region::Tuft => Node::Tuft,
    }) as usize
}

fn mirror(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Held by a limb: which, and the joint it hangs on. Anything else is just flesh.
fn limb(p: &Pinch) -> Option<(Part, Vec3)> {
    Some(match p.region {
        Region::WingL => (Part::WingL, look::SHOULDER),
        Region::WingR => (Part::WingR, mirror(look::SHOULDER)),
        Region::FootL => (Part::FootL, look::ANKLE),
        Region::FootR => (Part::FootR, mirror(look::ANKLE)),
        Region::Beak => (Part::BeakTop, look::JAW),
        Region::Tuft => (Part::Tuft, SCALP),
        _ => return None,
    })
}

/// What the flesh of a region slides around when it is drawn along the skin: the middle of the head, or of the trunk.
pub fn hub(r: Region) -> Vec3 {
    let mid = |a: Node, b: Node| (look::NODES[a as usize].0.y + look::NODES[b as usize].0.y) * 0.5;
    Vec3::Y * match r {
        Region::Head | Region::CheekL | Region::CheekR | Region::Beak | Region::Tuft => mid(Node::Head, Node::CheekL),
        _ => mid(Node::Belly, Node::Butt),
    }
}

/// Flesh that goes along with a spot, like rice cake: all of that side of the duck, less and less the further away, and
/// nowhere so steeply that it would fold. Drawn along the skin it slides around the middle of the duck, or it would go
/// through its head. Drawn out it becomes a wide round hill with a soft hollow around it.
#[derive(Clone, Copy)]
struct Lump {
    at: Vec3,
    out: Vec3,
    hub: Vec3,
    /// How it slides around the hub: a turn, less the identity. A body goes mostly straight on instead, so that its
    /// outline moves along and not only its skin.
    turn: Mat3,
    straight: Vec3,
    /// It piles up ahead, and reaches further that way and behind: for the slope there, and for the distance.
    ahead: Vec3,
    long: Vec3,
    /// How far it is drawn out, and which way. How much of that only the flesh near the fingers does (0 to 1), 1 over the
    /// radius squared of that, and how much thicker it gets there: see `DOUGH`.
    pull: Vec3,
    axis: Vec3,
    own: f32,
    root: f32,
    swell: f32,
    /// 1 over the radius squared of all that goes along; and what the fingertips do (see `TIP`): press it in, gather it, and rub
    /// it around.
    inv: f32,
    press: Vec3,
    grip: f32,
    twist: Vec3,
    /// From the first height to the second it begins to go along, for it stands on its feet; from the third to the last
    /// it ends, for a belly takes hardly any of the face along.
    ends: [f32; 4],
    /// A body that is drawn down spreads to all sides instead of hanging over its feet: how far it is drawn down.
    sag: f32,
}

impl Lump {
    fn new(r: Region, at: Vec3, out: Vec3, pull: Vec3, size: f32, loose: f32, bed: bool) -> Lump {
        let hub = hub(r);
        let trunk = hub.y < look::NECK.y;
        let ends = match (trunk, bed) {
            (true, false) => [0.02, 0.30, 0.60, 1.60],
            (false, false) => [0.0, 0.75, 8.0, 9.0],
            // The hem of the quilt lies at its neck: there head and trunk go their own ways.
            (true, true) => [0.02, 0.30, 0.55, 1.05],
            (false, true) => [0.45, 0.95, 8.0, 9.0],
        };
        // The spot itself goes all of the way, wherever it is.
        let pull = pull / level(ends, at.y).max(0.5);
        let (a, b) = (at - hub, at - hub + pull);
        let (la, lb) = (a.length().max(1e-3), b.length().max(1e-3));
        let (a, b) = (a / la, b / lb);
        let (along, off) = ((b - a) * la, lb - la);
        let mix = if trunk { 0.8 } else { 0.0 };
        // The further it is drawn, the more flesh goes along; along the skin more so, or it would pile up to a fold.
        let wide = size * (1.0 + 0.5 * loose) + 0.6 * off.abs();
        let long = wide + 1.2 * along.length();
        let (inv, less) = (1.0 / (wide * wide), 1.0 / (long * long));
        Lump {
            at,
            out,
            hub,
            turn: (Mat3::from_quat(Quat::from_rotation_arc(a, b)) - Mat3::IDENTITY) * (1.0 - mix),
            straight: along * mix,
            ahead: along * (0.5 * less),
            long: along.normalize_or_zero() * (inv - less).sqrt(),
            pull: b * off,
            axis: b,
            own: 0.0,
            root: 1.0,
            swell: 0.0,
            inv,
            press: Vec3::ZERO,
            grip: 0.0,
            twist: Vec3::ZERO,
            ends,
            sag: if trunk { (-pull.y).max(0.0) } else { 0.0 },
        }
    }
    /// Between fingers: see `DOUGH`. `left`: how much of that there still is.
    fn dough(self, size: f32, left: f32) -> Lump {
        let (own, root) = (DOUGH.0 * left, DOUGH.1 + DOUGH.2 * size);
        Lump { own, root: 1.0 / (root * root), swell: DOUGH.3 * own * self.pull.length(), ..self }
    }
    #[inline(always)]
    fn give(&self, rest: Vec3) -> Vec3 {
        let from = rest - self.at;
        let near = from.length_squared();
        let q = near * self.inv - from.dot(self.long).powi(2);
        if q >= 1.0 {
            return Vec3::ZERO;
        }
        // How much of the way it goes: all of it on a wide flat top, nothing at the rim. And how steeply that falls.
        let m = 1.0 - q;
        let (w, fall) = (m * m * m * (1.0 + 3.0 * q), 12.0 * q * m * m);
        let arm = rest - self.hub;
        let mut d = (self.turn * arm + self.straight) * w + arm * (from.dot(self.ahead) * fall);
        // Some of its volume it keeps: that makes the hollow.
        let keep = 0.3 * fall;
        // What the fingers have: all of it goes along at its end, and nothing where its root ends.
        let t = (near * self.root).min(1.0);
        let tip = (1.0 - t) * (1.0 - t) * (1.0 - t) * (1.0 + 3.0 * t);
        d += (from - self.axis * from.dot(self.axis)) * (self.swell * tip * t);
        let out = w + (tip - w) * self.own;
        d += self.pull * (out - q * keep) + from * (from.dot(self.pull) * self.inv * keep);
        let q = near * (1.0 / (TIP * TIP));
        if q < 1.0 {
            // What is pressed in wells up around the fingertips.
            let m = (1.0 - q) * (1.0 - q);
            let k = m * m;
            d += self.press * (m * (1.0 - 2.2 * q)) + self.twist.cross(from) * k - (from - self.out * from.dot(self.out)) * (self.grip * k * k);
        }
        d *= level(self.ends, rest.y);
        if self.sag > 0.0 {
            // The lower it is, the less it can still go down.
            let high = (rest.y - 0.20).max(0.01) * 0.65;
            if d.y < 0.0 {
                d.y *= high / (high * high + d.y * d.y).sqrt();
            }
            d += Vec3::new(rest.x, 0.0, rest.z * 0.4) * (0.4 * self.sag * smooth(0.80, 0.25, rest.y) * m * m * (3.0 - 2.0 * m));
        }
        d
    }
}

/// 0 below the first height, 1 from the second to the third, 0 again from the last.
#[inline(always)]
fn level([a, b, c, d]: [f32; 4], y: f32) -> f32 {
    smooth(a, b, y) * (1.0 - smooth(c, d, y))
}

/// From the ankle to the toes of the foot on the right of the picture; and how high its leg ends, inside of the belly.
const TOES: Vec3 = Vec3::new(0.064, -0.100, 0.290);
const LEG: f32 = 0.24;

#[derive(Clone, Copy)]
enum Pull {
    /// The whole piece comes along.
    Whole(Vec3),
    Lump(Lump),
    /// Turned around its joint, longer and thinner. `leg`: from this height on less and less of it goes down, and its end stays so
    /// much higher.
    Limb { root: Vec3, turn: Mat3, shift: Vec3, leg: (f32, f32) },
}

impl Pull {
    fn limb(root: Vec3, p: &Pinch) -> Pull {
        let arm = p.at - root;
        let (mut lever, mut own) = (arm, 1.0);
        if matches!(p.region, Region::FootL | Region::FootR) {
            // Sitting it shows us its soles. Held there or by its heel, below its joint or behind it, a foot would be turned and
            // drawn out any which way: it goes as if it was held by its toes.
            let toes = if root.x < 0.0 { mirror(TOES) } else { TOES };
            own = smooth(0.2, 0.7, arm.normalize_or_zero().dot(toes.normalize()));
            if own < 1.0 {
                lever = toes.lerp(arm, own);
            }
        }
        let l = lever.length().max(0.08);
        let u = lever / l;
        // The joint gives a little; the rest the limb has to do. It is not turned inside out.
        let mut to = lever + p.pull.x * 0.75;
        to += u * (l * 0.25 - to.dot(u)).max(0.0);
        let s = (to.length() / l).clamp(0.6, 2.2);
        let thin = 1.0 / s.sqrt();
        let along = Mat3::from_cols(u * u.x, u * u.y, u * u.z);
        let turn = Mat3::from_quat(Quat::from_rotation_arc(u, to.normalize())) * (Mat3::IDENTITY * thin + along * (s - thin));
        // Whatever is left over: the spot stays between the fingers.
        let shift = arm + p.pull.x - turn * arm;
        // (Drawn down like that a foot would come off. So the end of its leg stays up in the belly, and what is between that and
        // the fingers gets longer.)
        let leg = (p.at.y.clamp(0.17, 0.215), (1.0 - own) * (-shift.y).max(0.0));
        Pull::Limb { root, turn, shift, leg }
    }
    #[inline(always)]
    fn give(&self, rest: Vec3) -> Vec3 {
        match self {
            Pull::Whole(d) => *d,
            Pull::Lump(l) => l.give(rest),
            Pull::Limb { root, turn, shift, leg: (from, up) } => {
                let r = rest - *root;
                let d = *turn * r + *shift - r;
                if *up > 0.0 { d + Vec3::Y * (up * smooth(*from, LEG, rest.y)) } else { d }
            }
        }
    }
}

/// The curl on its head between fingers, or swinging on after them. Its stalk is drawn out and bent in one bow, from its foot
/// to its loop. That keeps its shape and turns with the end of the bow: drawn out spot by spot, the further
/// up the more, it would end in needles. It stays above the head: pressed down it gets shorter and flatter, less and less so,
/// and leans over to its side. Fingers that go further slip on it.
#[derive(Clone, Copy)]
struct Stalk {
    /// How it is turned before all that, see `Rig::face`.
    curl: Quat,
    /// At rest: its foot, and from there to the end of what bends.
    foot: Vec3,
    long: Vec3,
    /// The bow from the foot to where that end is now, as Bézier draws it: his two points in between, and that end. How far along
    /// it each eighth of the stalk is.
    bow: [Vec3; 3],
    steps: [f32; 9],
    /// How much thinner it is in the middle (below 1), and how the loop is pressed flat and turned.
    thin: f32,
    flat: Vec3,
    turn: Mat3,
}

impl Stalk {
    /// Pressed down the stalk gives way by so much at most, and the loop by this part of its height.
    const DROP: f32 = 0.050;
    const FLAT: f32 = 0.24;
    /// So far it leans over to its side then.
    const ASIDE: f32 = 0.12;
    /// The loop turns so much more than the stalk leans, and at most so far (radians): to the side that it curls to its tip
    /// would come down on the head, to the other one it only opens.
    const TURN: (f32, f32, f32) = (1.2, 0.60, 1.6);
    /// The gap that stays between the loop and the head, and the height that the stalk needs to bend in.
    const GAP: f32 = 0.030;
    const HIGH: f32 = 0.085;

    /// Does a spot of the curl at rest belong to its loop? That comes down again beside the stalk.
    #[inline(always)]
    fn beyond(rest: Vec3) -> bool {
        let [(low, wide), (end, _)] = [look::CURL[4], look::CURL[6]];
        rest.y > end.y || rest.y > low.y && rest.x.hypot(rest.z) > 1.5 * wide
    }

    /// `at`: where it is held, at rest. `pull`: how far that spot is drawn from the skin that it stands on. `curl`: see `Soft`.
    fn new(at: Vec3, pull: Vec3, curl: f32) -> Stalk {
        let curl = Quat::from_rotation_y(curl);
        let knot = |i: usize| curl * look::CURL[i].0;
        // All of the stalk bends, also when it is held low down: in the few rings below the fingers its bow would be a corner.
        let (foot, long, side) = (knot(3), knot(6) - knot(3), curl * Vec3::X);
        let at = curl * at;
        let (top, up) = (foot + long, long.normalize());
        let arm = at - top;
        // How far down: less and less.
        let most = (Stalk::DROP + Stalk::FLAT * arm.y.max(0.0)).min(0.5 * (at.y - foot.y).max(0.05));
        let sunk = if pull.y < 0.0 { most * (1.0 - (pull.y / most).exp()) } else { 0.0 };
        let left = (-pull.y).max(0.0) - sunk;
        let low = sunk / most;
        let flat = Vec3::new(1.0 + 0.10 * low, 1.0 - Stalk::FLAT * low, 1.0 + 0.10 * low);
        // What it cannot go down it goes aside: there where it is drawn to, else to the side that it curls to.
        let lean = ((pull.dot(side) + 0.05) / 0.05).tanh() * Stalk::ASIDE * (1.0 - (-left / Stalk::ASIDE).exp());
        let go = Vec3::new(pull.x, pull.y.max(0.0) - sunk, pull.z) + side * lean;
        // The loop turns with the stalk, but not towards us or away: it always shows us its broad side.
        let deep = curl * Vec3::Z;
        let to = (long + go - deep * (0.7 * go.dot(deep))).normalize_or(up);
        let axis = up.cross(to).normalize_or(Vec3::Z);
        let (more, right, left) = Stalk::TURN;
        let far = lerp(left, right, 0.5 + 0.5 * axis.cross(Vec3::Y).dot(side));
        let turn = Mat3::from_axis_angle(axis, far * (more * up.angle_between(to) / far).tanh());
        let along = turn * up;
        let turn = turn * Mat3::from_diagonal(flat);
        let mut end = at + go - turn * arm;
        // Neither the loop nor the end of the stalk comes too close to the head.
        let near = (6..look::CURL.len()).map(|i| look::skin(end + turn * (knot(i) - top)) - look::CURL[i].1);
        let less = near.fold(Stalk::HIGH - (end.y - foot.y), |l, d| l.max(Stalk::GAP - d));
        let soft = 0.015;
        end.y += if less < -soft { 0.0 } else if less < soft { (less + soft).powi(2) / (4.0 * soft) } else { less };
        let far = end.distance(foot);
        let mut o = Stalk { curl, foot, long, bow: [foot + up * (0.55 * far), end - along * (0.38 * far), end], steps: [0.0; 9], thin: 1.0, flat, turn };
        // Where it bends its rings stand closer.
        let spots: [(Vec3, Vec3); 9] = std::array::from_fn(|i| o.on(i as f32 / 8.0));
        let (mut far, mut bent) = (0.0, 0.0);
        let ways: [[f32; 2]; 8] = std::array::from_fn(|i| {
            let ([a, b], [u, v]) = ([spots[i].0, spots[i + 1].0], [spots[i].1, spots[i + 1].1]);
            (far, bent) = (far + a.distance(b), bent + u.angle_between(v));
            [far, bent]
        });
        for (s, [f, b]) in o.steps[1..].iter_mut().zip(ways) {
            *s = (f / far + 0.4 * b) / (1.0 + 0.4 * bent);
        }
        o.thin = (long.length() / far).sqrt().clamp(0.62, 1.25);
        o
    }
    /// A spot on the bow, and which way it goes on there.
    #[inline(always)]
    fn on(&self, t: f32) -> (Vec3, Vec3) {
        let (u, [a, b, end]) = (1.0 - t, self.bow);
        let (a, b, end) = (a - self.foot, b - self.foot, end - self.foot);
        let spot = self.foot + a * (3.0 * u * u * t) + b * (3.0 * u * t * t) + end * (t * t * t);
        (spot, (a * (u * u) + (b - a) * (2.0 * u * t) + (end - b) * (t * t)).normalize_or(Vec3::Y))
    }
    #[inline(always)]
    fn give(&self, rest: Vec3) -> Vec3 {
        let now = self.curl * rest;
        let s = if Stalk::beyond(rest) { 1.0 } else { (now.y - self.foot.y) / self.long.y };
        if s <= 0.0 {
            return Vec3::ZERO;
        }
        if s >= 1.0 {
            return self.bow[2] + self.turn * (now - self.foot - self.long) - now;
        }
        let i = (0..7).find(|i| s < self.steps[i + 1]).unwrap_or(7);
        let (spot, way) = self.on((i as f32 + (s - self.steps[i]) / (self.steps[i + 1] - self.steps[i]).max(1e-6)) / 8.0);
        let off = now - self.foot - self.long * s;
        let thin = 1.0 + (self.thin - 1.0) * 16.0 * (s * (1.0 - s)).powi(2);
        spot + Quat::from_rotation_arc(self.long.normalize(), way) * (off * (Vec3::ONE + (self.flat - Vec3::ONE) * s) * thin) - now
    }
}

/// Eyes and beak go along with the flesh, a moment late, and keep most of their shape: they are not smeared by it.
#[derive(Clone, Copy)]
struct Face {
    /// Eyes, corners of the beak: where they sit, how far they go, and how much further that is than the flesh there.
    marks: [(Vec3, Vec3, Vec3); 4],
    gaze: [Vec3; 2],
    skull: Mat3,
    /// The beak itself is held.
    bill: Option<Pull>,
    /// This is the beak, and not the skin around it.
    horn: bool,
}

impl Face {
    /// How the beak is dragged at a spot between its corners.
    #[inline(always)]
    fn drag(&self, x: f32) -> Vec3 {
        let k = (x / look::BEAK_HALF * 0.5 + 0.5).clamp(0.0, 1.0);
        self.marks[3].1.lerp(self.marks[2].1, k * k * (3.0 - 2.0 * k))
    }
    #[inline(always)]
    fn hold(&self, rest: Vec3, d: Vec3) -> Vec3 {
        if self.horn {
            return d + self.drag(rest.x);
        }
        let mut d = d;
        // The skin around comes along softly; without that there would be a crease around every eye.
        let (mut sum, mut all) = (Vec3::ZERO, 1e-9);
        for (at, _, more) in &self.marks {
            let q = (rest - *at).length_squared() * (1.0 / (0.36 * 0.36));
            if q < 1.0 {
                let m = (1.0 - q) * (1.0 - q);
                let w = m * m * (1.0 + 2.0 * q);
                sum += *more * w;
                all += w;
            }
        }
        d += sum / f32::max(all, 1.0);
        if rest.z < 0.0 || rest.y < look::NECK.y - 0.1 {
            return d;
        }
        let w = ring(rest.x / (look::BEAK_HALF * 1.1), (rest.y - look::JAW.y) / 0.13);
        if w > 0.0 {
            let own = self.bill.map_or(Vec3::ZERO, |b| b.give(rest));
            d += (self.drag(rest.x) + own - d) * (0.3 * w);
        }
        for ((at, shift, _), gaze) in self.marks[..2].iter().zip(&self.gaze) {
            let r = rest - *at;
            // The brow above it is part of it.
            let w = ring(r.x / (EYE_W * 1.30), (r.y - 0.040) / (EYE_H * 1.50));
            if w > 0.0 {
                // Only sideways: a dent goes through under the eye, or the eye would stand out as a disc.
                d += (*shift - self.skull * r - d).reject_from_normalized(*gaze) * (0.7 * w);
            }
        }
        d
    }
}

/// 1 in the middle of an ellipse, not much less at its rim, and 0 further out than a little over twice as far.
#[inline(always)]
fn ring(x: f32, y: f32) -> f32 {
    let k = (1.0 - (x * x + y * y) * 0.21).max(0.0);
    k * k * (3.0 - 2.0 * k)
}

#[derive(Clone, Copy)]
enum Ball {
    None,
    Skin(f32),
    Along(Vec3),
}

/// From a spot of the skin to where it is on the ball. `fluff`: its plumage stands on end, but not in its face.
fn bloat(p: Vec3, fluff: f32) -> Vec3 {
    let r = p - CORE;
    let l = r.length().max(0.05);
    let u = r / l;
    let tufts = (u.x * 10.5).cos() * (u.y * 10.5).sin() * (u.z * 10.5).cos();
    u * (ROUND + fluff * tufts * smooth(0.80, 0.55, u.z) - l)
}

/// See `Soft::on`.
pub struct Touched {
    pulls: [Pull; PINCHES],
    n: usize,
    stalk: Option<Stalk>,
    face: Option<Face>,
    ball: Ball,
}

impl Touched {
    #[inline(always)]
    fn flesh(&self, rest: Vec3) -> Vec3 {
        let mut d = Vec3::ZERO;
        for p in &self.pulls[..self.n] {
            d += p.give(rest);
        }
        self.stalk.as_ref().map_or(d, |s| d + s.give(rest))
    }
    /// Nothing at all: then nobody needs to ask for every corner.
    pub fn calm(&self) -> bool {
        self.n == 0 && self.stalk.is_none() && self.face.is_none() && matches!(self.ball, Ball::None)
    }
    /// The same, but for what eyes and beak do to the skin around them.
    pub fn bare(self) -> Touched {
        Touched { face: None, ..self }
    }
    /// How far a corner of the piece is drawn from where it rests.
    #[inline(always)]
    pub fn give(&self, rest: Vec3) -> Vec3 {
        let d = self.flesh(rest);
        let d = match &self.face {
            Some(f) => f.hold(rest, d),
            None => d,
        };
        match self.ball {
            Ball::None => d,
            Ball::Skin(k) => d + bloat(rest, 0.05) * k,
            Ball::Along(b) => d + b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Area, Pet, Pointer};
    use crate::util::Now;
    use std::f32::consts::PI;

    /// It stands there turned so far, and does nothing at all.
    struct Stand(f32);
    impl crate::acts::Act for Stand {
        fn name(&self) -> &'static str {
            "stand"
        }
        fn step(&mut self, c: &mut crate::acts::Ctx) -> crate::acts::Flow {
            (c.pose.life, c.pose.curious, c.pose.yaw) = (0.0, 0.0, self.0);
            crate::acts::Flow::Stay
        }
    }

    /// The duck on a desktop, and a hand.
    struct Play {
        p: Pet,
        t: f64,
        yaw: f32,
        hand: Vec2,
    }

    /// What is seen around a place: colours as eyes tell them apart (CIE Lab), row by row.
    struct Seen(Vec<Vec3>, i32);

    impl Play {
        fn new(size: u8, yaw: f32) -> Play {
            let mut p = Pet::new(3, Play::now(0.0));
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(800.0, 600.0);
            (p.settings.talk, p.settings.size) = (false, size);
            p.come_home();
            let mut s = Play { p, t: 0.0, yaw, hand: Vec2::ZERO };
            s.stand(0.0);
            s.run(1.0);
            s
        }
        fn now(t: f64) -> Now {
            Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }.later(t)
        }
        fn stand(&mut self, fade: f32) {
            self.p.play(Box::new(Stand(self.yaw)), fade);
        }
        fn run(&mut self, secs: f32) {
            for _ in 0..(secs * 60.0).round() as usize {
                self.t += 1.0 / 60.0;
                self.p.tick(1.0 / 60.0, Play::now(self.t));
            }
        }
        /// Fingers close on what is seen there: duck units from the spot between its feet, y up.
        fn take(&mut self, x: f32, y: f32) {
            self.p.frame();
            self.hand = self.p.spot + Vec2::new(x, -y) * self.p.unit();
            assert!(self.p.pointer(Pointer::Down(self.hand)), "nothing there at {x} {y}");
        }
        /// The hand goes so far within so many seconds.
        fn go(&mut self, x: f32, y: f32, secs: f32) {
            let (from, n) = (self.hand, (secs * 60.0).ceil());
            for i in 1..=n as usize {
                self.hand = from + Vec2::new(x, -y) * (self.p.unit() * i as f32 / n);
                self.p.pointer(Pointer::Move(self.hand));
                self.run(1.0 / 60.0);
            }
        }
        /// It is let go, and does nothing about it.
        fn up(&mut self) {
            self.p.pointer(Pointer::Up(self.hand));
            self.stand(0.08);
        }
        /// Up to `far` pixels around the hand, before a ground of that grey.
        fn seen(&mut self, far: i32, ground: f32) -> Seen {
            let f = self.p.frame();
            let (x, y) = (self.hand.x as i32 - f.x, self.hand.y as i32 - f.y);
            let at = |i: i32, j: i32| {
                let inside = i >= 0 && j >= 0 && i < f.body.w as i32 && j < f.body.h as i32;
                let [r, g, b, a] = if inside { f.body.px[j as usize * f.body.w + i as usize] } else { [0; 4] }.map(|v| v as f32 / 255.0);
                let line = |v: f32| { let v = v + ground * (1.0 - a); if v > 0.04045 { ((v + 0.055) / 1.055).powf(2.4) } else { v / 12.92 } };
                let (r, g, b) = (line(r), line(g), line(b));
                let root = |v: f32| if v > 0.008856 { v.cbrt() } else { 7.787 * v + 16.0 / 116.0 };
                let x = root((0.4125 * r + 0.3576 * g + 0.1804 * b) / 0.9505);
                let y = root(0.2127 * r + 0.7152 * g + 0.0722 * b);
                let z = root((0.0193 * r + 0.1192 * g + 0.9503 * b) / 1.0888);
                Vec3::new(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z))
            };
            Seen((-far..=far).flat_map(|j| (-far..=far).map(move |i| (x + i, y + j))).map(|(i, j)| at(i, j)).collect(), far)
        }
    }

    /// The curl on its head as it is seen: how many pixels of it above its foot, how far (duck units) the furthest of them is
    /// from there; and how wide its stalk is where it is thinnest, 1 as wide as at rest.
    struct Curl {
        seen: usize,
        long: f32,
        thin: f32,
        /// How much of it is seen in front of the head, and not above it: 0 to 1.
        fallen: f32,
    }

    impl Play {
        fn curl(&mut self) -> Curl {
            let (unit, foot, head) = (self.p.unit(), self.p.where_is(look::CURL[3].0), look::CURL[3].0.y + 0.03);
            let f = self.p.frame();
            let (w, h, corner) = (f.body.w, f.body.h, Vec2::new(f.x as f32, f.y as f32));
            let own = self.p.rig.fronts(w, h, |mat, at, _| [if mat == Part::Tuft as u8 && at.y > head { 255.0 } else { 0.0 }, 0.0, 0.0]);
            let at = |i: usize| Vec2::new((i % w) as f32, (i / w) as f32) + corner;
            let seen: Vec<Vec2> = (0..w * h).filter(|i| own[*i][0] > 127).map(at).collect();
            let long = seen.iter().map(|p| p.distance(foot)).fold(0.0, f32::max) / unit;
            // Rings of ten corners, after six of its hem: how wide each is across the way that the stalk goes there.
            let cam = crate::rig::Cam::new(0.0, 0.0, unit, 0.0);
            let now: Vec<Vec2> = self.p.rig.now(Part::Tuft, &cam).map(|p| p.truncate()).collect();
            let rest: Vec<Vec2> = self.p.rig.flesh(Part::Tuft).pos.iter().map(|p| p.truncate()).collect();
            let wide = |o: &[Vec2], r: usize| {
                let ring = |r: usize| &o[(6 + r) * 10..][..10];
                let mid = |r: usize| ring(r).iter().sum::<Vec2>() / 10.0;
                let across = (mid(r + 1) - mid(r - 1)).perp().normalize_or_zero();
                let (a, b) = ring(r).iter().map(|p| p.dot(across)).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
                b - a
            };
            let thin = (1..15).map(|r| wide(&now, r) / wide(&rest, r)).fold(f32::MAX, f32::min);
            // The head as it is seen, without the hill that the curl stands on: from one side of that to the other.
            let skin = self.p.rig.fronts(w, h, |mat, at, _| [if mat == Part::Skin as u8 || mat == Part::Tuft as u8 && at.y <= head { 255.0 } else { 0.0 }, 0.0, 0.0]);
            let top = |x: usize| (0..h).find(|y| skin[y * w + x][0] > 127).unwrap_or(h);
            let fallen = seen.iter().map(|p| *p - corner).filter(|p| p.y as usize > top(p.x as usize)).count() as f32 / seen.len().max(1) as f32;
            Curl { seen: seen.len(), long, thin, fallen }
        }
    }

    impl Seen {
        /// How different the colours are within `r` pixels, on average, when the later picture is shifted a little to where it
        /// fits best: that it sways does not count. 2.3 is what eyes just notice.
        fn apart(&self, later: &Seen, r: i32) -> f32 {
            let (w, s) = (2 * self.1 + 1, self.1 - r);
            let at = |s: &Seen, x: i32, y: i32| s.0[((y + s.1) * w + x + s.1) as usize];
            let spots: Vec<(i32, i32)> = (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))).filter(|(x, y)| x * x + y * y <= r * r).collect();
            let shifts = (-s..=s).step_by(2).flat_map(|y| (-s..=s).step_by(2).map(move |x| (x, y)));
            let mean = |(u, v): (i32, i32)| spots.iter().map(|(x, y)| at(self, *x, *y).distance(at(later, x + u, y + v))).sum::<f32>() / spots.len() as f32;
            shifts.map(mean).fold(f32::MAX, f32::min)
        }
    }

    /// Pressed with a finger, flesh that faces us shows a hollow as rice cake does: on its belly, its forehead, between its
    /// eyes, on its back, at every size and before every ground, and as long as the finger stays. Let go, it jumps out, goes in
    /// once more, and is gone.
    #[test]
    fn a_finger_leaves_a_hollow() {
        let mut bad = vec![];
        for (what, x, y, yaw) in [("belly", 0.0, 0.45, 0.0), ("low belly", 0.12, 0.38, 0.0), ("chest", 0.25, 0.80, 0.0), ("forehead", 0.0, 1.52, 0.0), ("face", 0.0, 1.36, 0.0), ("back", 0.25, 0.86, PI), ("butt", -0.20, 0.38, PI)] {
            for (size, ground) in [(0, 1.0), (1, 1.0), (2, 1.0), (1, 0.12)] {
                let mut s = Play::new(size, yaw);
                let (r, slide) = ((0.2 * s.p.unit()) as i32, (0.06 * s.p.unit()) as i32);
                s.take(x, y);
                s.p.pointer(Pointer::Lost);
                s.stand(0.0);
                s.run(2.0);
                let before = s.seen(r + slide, ground);
                let look = |s: &mut Play, secs: f32| { s.run(secs); before.apart(&s.seen(r + slide, ground), r) };
                s.take(x, y);
                let held = look(&mut s, 0.5);
                s.up();
                let swing: Vec<f32> = (0..30).map(|_| look(&mut s, 1.0 / 60.0)).collect();
                let most = |from: usize, to: usize| swing[from..to].iter().copied().fold(0.0, f32::max);
                let (out, again, gone) = (most(6, 15), most(16, 30), look(&mut s, 0.7));
                s.take(x, y);
                let long = look(&mut s, 2.0);
                let said = format!("{what}, size {size}, ground {ground}: held {held:.1}, for long {long:.1}, let go {out:.1} {again:.1} {gone:.1}");
                println!("{said}");
                if held < 6.0 || long < 5.0 || out < 2.3 || again < 2.3 || gone > 1.0 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Asleep at night, too, by its bedside lamp: poked, it smacks its lips and turns its head under a finger that keeps still, and
    /// the hollow stays.
    #[test]
    fn a_sleeper_has_a_hollow_at_night() {
        let mut bad = vec![];
        for (size, ground) in [(0, 1.0), (1, 1.0), (2, 1.0), (1, 0.12)] {
            for (x, y) in [(-0.45, 1.50), (-0.45, 1.35), (-0.72, 1.30)] {
                let mut s = Play::new(size, 0.0);
                s.t = 8.0 * 3600.0;
                s.p.play(crate::acts::by_name("sleep", "asleep").unwrap(), 0.0);
                s.run(3.0);
                s.take(x, y);
                // One moment, with the hollow and without it.
                let r = (0.2 * s.p.unit()) as i32;
                let mut look = |secs: f32| {
                    s.run(secs);
                    let with = s.seen(r, ground);
                    let dent = std::mem::take(&mut s.p.soft.held().unwrap().dent);
                    s.p.redraw();
                    let without = s.seen(r, ground);
                    s.p.soft.held().unwrap().dent = dent;
                    without.apart(&with, r)
                };
                let (held, long) = (look(0.5), look(2.0));
                let said = format!("size {size}, ground {ground}, at {x} {y}: held {held:.1}, for long {long:.1}");
                println!("{said}");
                if held < 6.0 || long < 6.0 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Drawn up and let go the curl on its head swings on, as often and as fast as ever. It gets shorter then and leans over, but at
    /// no moment does it dive into the head.
    #[test]
    fn a_curl_let_go_stays_in_sight() {
        let mut bad = vec![];
        for (size, x, y) in [(0, 0.0, 0.8), (1, 0.0, 0.8), (1, 0.55, 0.55), (1, -0.55, 0.55), (1, 0.0, -0.6), (2, 0.0, 0.8)] {
            let mut s = Play::new(size, 0.0);
            let rest = s.curl();
            s.take(0.0, 2.02);
            s.go(x, y, 0.15);
            s.run(0.4);
            s.up();
            let (mut long, mut seen, mut high) = (f32::MAX, usize::MAX, vec![]);
            for _ in 0..90 {
                s.run(1.0 / 60.0);
                let c = s.curl();
                (long, seen) = (long.min(c.long), seen.min(c.seen));
                high.push(s.p.where_is(look::CURL[3].0).y - s.p.where_is(look::CURL[8].0).y);
            }
            // When it was highest: once in every swing.
            let tops: Vec<f32> = (1..89).filter(|i| high[*i] >= high[i - 1] && high[*i] > high[i + 1]).map(|i| i as f32 / 60.0).collect();
            let said = format!("size {size}, drawn by {x} {y}: at least {:.2} long, {:.2} of it seen, highest at {tops:.2?}", long / rest.long, seen as f32 / rest.seen as f32);
            println!("{said}");
            let tone = Feel::default().tone(flesh(Region::Tuft).tone);
            let once = 1.0 / (tone.hz * (1.0 - tone.damp * tone.damp).sqrt());
            let even = y < 0.7 || tops.len() >= 3 && (tops[2] - tops[0] - 2.0 * once).abs() < 0.05;
            if long < 0.6 * rest.long || seen * 2 < rest.seen || !even {
                bad.push(said);
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    impl Play {
        /// The sharpest corner in the edge of its stalk, on the outer side of the bow: so far (degrees) it turns there from one
        /// ring to the next, between its foot and where its loop begins to curl.
        fn corner(&mut self) -> f32 {
            self.p.frame();
            let cam = crate::rig::Cam::new(0.0, 0.0, self.p.unit(), 0.0);
            let now: Vec<Vec2> = self.p.rig.now(Part::Tuft, &cam).map(|p| p.truncate()).collect();
            let ring = |r: usize| &now[(6 + r) * 10..][..10];
            let mid = |r: usize| ring(r).iter().sum::<Vec2>() / 10.0;
            let edge = |side: f32| -> Vec<Vec2> {
                (0..6).map(|r: usize| {
                    let across = (mid(r + 1) - mid(r.saturating_sub(1))).perp().normalize() * side;
                    mid(r) + across * ring(r).iter().map(|p| (*p - mid(r)).dot(across)).fold(0.0, f32::max)
                }).collect()
            };
            let long = |e: &[Vec2]| e.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
            let (one, other) = (edge(1.0), edge(-1.0));
            let outer = if long(&one) > long(&other) { one } else { other };
            outer.windows(3).map(|p| (p[1] - p[0]).perp_dot(p[2] - p[1]).atan2((p[1] - p[0]).dot(p[2] - p[1])).abs().to_degrees()).fold(0.0, f32::max)
        }
    }

    /// Held by its stalk and drawn aside, the curl bends in a bow, and not in a corner at its foot.
    #[test]
    fn a_curl_held_by_its_stalk_bends_in_a_bow() {
        let mut bad = vec![];
        for y in [1.92, 1.97] {
            for (x, up) in [(-0.6, 0.0), (0.6, 0.0), (-0.45, -0.45), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45), (0.0, -0.6)] {
                let mut s = Play::new(1, 0.0);
                s.take(0.0, y);
                s.go(x, up, 0.15);
                s.run(0.5);
                let sharp = s.corner();
                let said = format!("held at {y}, drawn by {x} {up}: its sharpest corner turns by {sharp:.0} degrees");
                println!("{said}");
                if sharp > 50.0 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Drawn down or aside, the curl bends as one round stalk with a loop: nowhere as thin as a needle, and it stays above the
    /// head. Fingers that want more slip on it.
    #[test]
    fn a_curl_bends_in_one_piece() {
        let mut bad = vec![];
        for size in 0..3 {
            for (x, y) in [(0.0, -0.6), (0.6, 0.0), (-0.6, 0.0), (0.45, -0.45), (-0.45, -0.45)] {
                let mut s = Play::new(size, 0.0);
                let rest = s.curl();
                s.take(0.0, 2.02);
                s.go(x, y, 0.15);
                s.run(0.5);
                let held = s.curl();
                s.up();
                let later: Vec<Curl> = (0..12).map(|_| { s.run(0.05); s.curl() }).collect();
                let all = || std::iter::once(&held).chain(&later);
                let (thin, fallen) = (all().map(|c| c.thin).fold(f32::MAX, f32::min), all().map(|c| c.fallen).fold(0.0, f32::max));
                let long = all().map(|c| c.long).fold(f32::MAX, f32::min) / rest.long;
                let said = format!("size {size}, drawn by {x} {y}: at its thinnest {thin:.2}, {fallen:.2} of it before the head, at least {long:.2} long");
                println!("{said}");
                if thin < 0.5 || fallen > 0.05 || long < 0.6 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    impl Play {
        /// Of a stretch of columns of the picture (desktop pixels), the most side by side for which this says no. It is told
        /// the column, and how bright a pixel is before a white ground (0 to 255) and how much of the duck is there (0 to 1).
        fn gap(&mut self, columns: std::ops::Range<i32>, there: impl Fn(i32, &dyn Fn(i32, i32) -> (f32, f32)) -> bool) -> usize {
            let f = self.p.frame();
            let at = |x: i32, y: i32| {
                let (x, y) = (x - f.x, y - f.y);
                let inside = x >= 0 && y >= 0 && x < f.body.w as i32 && y < f.body.h as i32;
                let [r, g, b, a] = if inside { f.body.px[y as usize * f.body.w + x as usize] } else { [0; 4] }.map(|v| v as f32);
                (0.3 * r + 0.6 * g + 0.1 * b + 255.0 - a, a / 255.0)
            };
            columns.fold((0, 0), |(most, run), x| if there(x, &at) { (most, 0) } else { (most.max(run + 1), run + 1) }).0
        }
    }

    /// It stands and looks about, and nobody touches it: then its curl is drawn just as it would be without all this.
    #[test]
    fn a_curl_that_only_sways_is_not_bent() {
        let (mut most, mut wide, mut all) = (0.0f32, 0.0f32, 0);
        for (name, with) in [[("idle", ""); 5].as_slice(), &[("gesture", "wag")]].concat() {
            let mut s = Play::new(1, 0.0);
            s.p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
            let own = s.p.doing();
            while s.p.doing() == own && all % 600 < 599 {
                s.run(1.0 / 60.0);
                let soft = &s.p.soft;
                (most, wide, all) = (most.max(soft.bends()), wide.max(soft.nodes[Node::Tuft as usize].x.length()), all + 1);
            }
            all += 600 - all % 600;
        }
        println!("it swings by {wide} and is bent by {most}");
        assert!(wide > 0.03 && most == 0.0, "it swings by {wide} and is bent by {most}");
    }

    /// While the curl swings, the line around its foot has no gap, whatever set it off.
    #[test]
    fn the_foot_of_a_swinging_curl_has_its_line() {
        let mut bad = vec![];
        for size in 0..3 {
            for (x, y, by) in [(0.02, 1.62, Vec2::ZERO), (0.55, 1.05, Vec2::new(0.45, 0.05)), (0.0, 2.02, Vec2::new(0.0, 0.6)), (0.0, 2.02, Vec2::new(0.5, 0.2))] {
                let mut s = Play::new(size, 0.0);
                s.take(x, y);
                s.go(by.x, by.y, 0.1);
                s.run(0.1);
                s.up();
                if by == Vec2::ZERO {
                    s.p.play(crate::acts::by_name("react", "head:2").unwrap(), 0.08);
                }
                let (mut most, mut often) = (0, 0);
                for _ in 0..80 {
                    s.run(1.0 / 60.0);
                    let (foot, unit) = (s.p.where_is(look::CURL[3].0), s.p.unit());
                    let (from, high) = ((foot.y + 0.07 * unit) as i32, (0.6 * unit) as i32);
                    // Up from inside of the head to where the duck ends: there it has to be dark.
                    let gap = s.gap((foot.x - 0.22 * unit) as i32..(foot.x + 0.22 * unit) as i32, |x, at| {
                        let end = (0..high).find(|i| at(x, from - i).1 < 0.5).unwrap_or(0);
                        (end - 4..=end).any(|i| at(x, from - i).0 < 244.0)
                    });
                    (most, often) = (most.max(gap), often + (gap > 1) as i32);
                }
                let said = format!("size {size}, pressed at {x} {y} and drawn by {by}: at most {most} pixels without a line, in {often} pictures of 80");
                println!("{said}");
                if most > 1 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// When it draws in its head, one line goes under its chin from side to side.
    #[test]
    fn a_chin_that_is_drawn_in_has_one_line() {
        let mut bad = vec![];
        for size in 0..3 {
            for (name, with, from, to) in [("react", "head:2", 0.15, 1.18), ("tease", "2", 0.1, 0.72)] {
                let mut s = Play::new(size, 0.0);
                s.p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
                s.run(from);
                let (mut most, mut often, mut all) = (0, 0, 0);
                while from + all as f32 / 30.0 < to {
                    s.run(1.0 / 30.0);
                    let (chin, unit, mid) = (s.p.where_is(Vec3::new(0.0, 0.88, 0.57)), s.p.unit(), s.p.spot.x);
                    let gap = s.gap((mid - 0.55 * unit) as i32..(mid + 0.55 * unit) as i32, |x, at| {
                        ((chin.y - 0.05 * unit) as i32..(chin.y + 0.12 * unit) as i32).any(|y| at(x, y).0 + 5.0 < at(x, y - 2).0.min(at(x, y + 2).0))
                    });
                    (most, often, all) = (most.max(gap), often + (gap > 1) as i32, all + 1);
                }
                let said = format!("size {size}, {name} {with}: at most {most} pixels without a line, in {often} pictures of {all}");
                println!("{said}");
                if most > 1 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    impl Play {
        /// How much of a wing or a foot is seen, 1 when nothing lies before it; and how much of it is before the body, and not beside or
        /// below it. (A leg may stay behind the belly.)
        fn limb(&mut self, limb: Part) -> [f32; 2] {
            let f = self.p.frame();
            let (w, h) = (f.body.w, f.body.h);
            let own = self.p.rig.fronts(w, h, |mat, _, _| [if mat == limb as u8 { 255.0 } else { 0.0 }, 0.0, 0.0]);
            let cam = crate::rig::Cam::new(0.0, 0.0, 1.0, 0.0);
            let seen = |p: &Vec2| {
                let around = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y)));
                around.map(|(x, y)| (p.x as i32 + x, p.y as i32 + y)).any(|(x, y)| x >= 0 && y >= 0 && x < w as i32 && y < h as i32 && own[y as usize * w + x as usize][0] > 127)
            };
            // How far down the body goes in each column of the picture, and how far to both sides in each row.
            let (mut low, mut wide) = (vec![0.0f32; w / 4 + 1], vec![[f32::MAX, 0.0]; h / 4 + 1]);
            for p in self.p.rig.now(Part::Skin, &cam).map(|p| cam.at(p)) {
                let (l, r) = (&mut low[p.x as usize / 4], &mut wide[p.y as usize / 4]);
                (*l, *r) = (l.max(p.y), [r[0].min(p.x), r[1].max(p.x)]);
            }
            let before = |p: &Vec2| { let [from, to] = wide[p.y as usize / 4]; p.y < low[p.x as usize / 4] && p.x > from && p.x < to };
            let leg = |p: &Vec3| matches!(limb, Part::FootL | Part::FootR) && p.y > 0.10;
            let spots: Vec<Vec2> = self.p.rig.now(limb, &cam).zip(&self.p.rig.flesh(limb).pos).filter(|(_, rest)| !leg(rest)).map(|(p, _)| cam.at(p)).collect();
            [&seen as &dyn Fn(&Vec2) -> bool, &before].map(|there| spots.iter().filter(|p| there(p)).count() as f32 / spots.len() as f32)
        }
    }

    /// It sits and shows us its soles. Drawn by one foot or by a wing it leans after that, and its belly does not go over the other
    /// foot.
    #[test]
    fn its_belly_leaves_the_other_foot_alone() {
        let mut bad = vec![];
        for size in 0..3 {
            for (what, x, y, u, v) in [("foot", 0.45, 0.20, 0.0, 0.39), ("foot", 0.45, 0.20, -0.36, 0.25), ("foot", 0.45, 0.20, 0.36, 0.20), ("wing", 0.62, 0.50, -0.50, -0.10)] {
                for (side, other) in [(1.0, Part::FootR), (-1.0, Part::FootL)] {
                    let mut s = Play::new(size, 0.0);
                    s.p.play(crate::acts::by_name("sit", "").unwrap(), 0.0);
                    s.run(4.0);
                    let rest = s.limb(other)[0];
                    s.take(x * side, y);
                    s.go(u * side, v, 0.3);
                    let least = (0..12).map(|_| { s.run(0.05); s.limb(other)[0] }).fold(f32::MAX, f32::min);
                    let said = format!("size {size}, a {what} at {:.2} drawn by {:.2} {v}: {least:.2} of the other foot is seen, {rest:.2} before", x * side, u * side);
                    println!("{said}");
                    if least < rest - 0.03 {
                        bad.push(said);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    impl Play {
        /// A foot as we see it now: how broad it is from its inner to its outer toes, 1 as broad as at rest; how much it stands on
        /// its edge, 1 when these are as high above each other as they are apart; how long it is; and how far the end of its leg is
        /// below the edge of the belly (duck units).
        fn sole(&mut self, foot: Part) -> [f32; 4] {
            self.p.frame();
            let (side, cam) = (if foot == Part::FootL { 1.0 } else { -1.0 }, crate::rig::Cam::new(0.0, 0.0, self.p.unit(), 0.0));
            let (rest, now) = (self.p.rig.flesh(foot).pos.clone(), self.p.rig.now(foot, &cam).collect::<Vec<_>>());
            let ahead = (TOES * Vec3::new(side, 0.0, 1.0)).normalize();
            let last = |way: Vec3| (0..rest.len()).max_by(|a, b| rest[*a].dot(way).total_cmp(&rest[*b].dot(way))).unwrap_or(0);
            let (heel, toes, left, right) = (last(-ahead), last(ahead), last(ahead.cross(Vec3::Y)), last(Vec3::Y.cross(ahead)));
            let (wide, was) = (now[right] - now[left], rest[right] - rest[left]);
            let leg = cam.at(now[last(Vec3::Y)]);
            let low = self.p.rig.now(Part::Skin, &cam).map(|p| cam.at(p)).filter(|p| (p.x - leg.x).abs() < 0.08 * cam.unit).fold(f32::MIN, |low, p| low.max(p.y));
            [wide.x / was.x, (wide.y / wide.x).abs(), now[toes].distance(now[heel]) / rest[toes].distance(rest[heel]), (leg.y - low) / cam.unit]
        }
    }

    /// Drawn in over the belly, straight or upwards, a wing goes in front of it, and nothing of it sinks into the flesh. So does a
    /// foot that is drawn up, and does not shove the belly up instead; and the right one does as the left one does.
    #[test]
    fn what_is_drawn_over_the_belly_is_seen_whole() {
        let wing = [(-0.2, 0.0, 0.5), (-0.4, 0.0, 0.6), (-0.6, 0.0, 0.6), (-0.8, 0.0, 0.6), (-0.5, 0.5, 0.5), (-0.3, 0.7, 0.45)];
        let foot = [(0.0, 0.2, 0.13), (0.0, 0.4, 0.22), (0.0, 0.6, 0.27), (0.0, 0.85, 0.65), (0.2, 0.6, 0.22), (-0.2, 0.6, 0.27)];
        let mut bad = vec![];
        for size in 0..3 {
            for (what, limbs, x, y, ways) in [("wing", [Part::WingL, Part::WingR], 0.80, 0.42, wing), ("foot", [Part::FootL, Part::FootR], 0.29, 0.06, foot)] {
                for (u, v, least) in ways {
                    let [right, left] = [1.0, -1.0].map(|side| {
                        let mut s = Play::new(size, 0.0);
                        s.take(x * side, y);
                        s.go(u * side, v, 0.15);
                        s.run(0.5);
                        s.limb(limbs[(side < 0.0) as usize])
                    });
                    let said = format!("size {size}, a {what} drawn by {u} {v}: on the right of the picture {:.2} of it is seen, {:.2} before the body; on the left {:.2}, {:.2}", right[0], right[1], left[0], left[1]);
                    println!("{said}");
                    if right[0].min(left[0]) < 0.95 || right[1].min(left[1]) < least || (right[1] - left[1]).abs() > 0.08 {
                        bad.push(said);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Sitting over its book, or asleep under it, it shows us its soles. Drawn at by a sole or a heel, whichever way, a foot stays a
    /// foot: it does not stand on its edge like a blade, it is not drawn out to a strip, and it does not come off. Not while it
    /// swings back either.
    #[test]
    fn a_foot_held_by_its_heel_keeps_its_shape() {
        let mut bad = vec![];
        let holds = [("book", 4.0, 0.30, 0.08), ("book", 9.8, 0.30, 0.08), ("book", 9.8, -0.34, 0.02), ("owl", 4.0, -0.36, 0.02), ("sit", 2.0, 0.20, 0.06), ("idle", 1.0, 0.32, 0.02)];
        for (act, at, x, y) in holds {
            for (u, v) in [(0.0, 0.0), (0.0, 0.45), (0.35, 0.2), (-0.35, 0.2), (0.35, 0.0), (0.0, -0.3), (-0.2, -0.25)] {
                let mut s = Play::new(1, 0.0);
                s.p.play(crate::acts::by_name("big", act).or_else(|| crate::acts::by_name(act, "")).unwrap(), 0.0);
                s.run(at);
                s.take(x, y);
                s.go(u * x.signum(), v, 0.15);
                s.run(0.4);
                let limb = match s.p.soft.held().map(|p| p.region) { Some(Region::FootL) => Part::FootL, Some(Region::FootR) => Part::FootR, r => panic!("{act} at {at}: {r:?} is held") };
                let mut worst = s.sole(limb);
                s.up();
                for _ in 0..5 {
                    s.run(1.0 / 60.0);
                    let [wide, edge, long, off] = s.sole(limb);
                    worst = [worst[0].min(wide), worst[1].max(edge), worst[2].max(long), worst[3].max(off)];
                }
                let [wide, edge, long, off] = worst;
                let said = format!("{act} at {at}, {limb:?} drawn by {u} {v}: {wide:.2} as broad, on its edge {edge:.2}, {long:.2} as long, its leg {off:+.2} below the belly");
                println!("{said}");
                if wide < 0.55 || edge > 0.8 || long > 1.6 || off > 0.0 {
                    bad.push(said);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// When it turns its back on us, the upper half of its body is its back, the lower half its bottom, and so is the tail. Each
    /// swings in its own way. From the front there is neither.
    #[test]
    fn its_rear_is_a_back_and_a_bottom() {
        for yaw in [PI, 2.4, -2.4, 0.0] {
            let mut s = Play::new(1, yaw);
            let (u, spot) = (s.p.unit(), s.p.spot);
            let f = s.p.frame();
            let foot = spot - Vec2::new(f.x as f32, f.y as f32);
            let (mut back, mut butt) = (vec![], vec![]);
            for (i, j) in (-25..=25).flat_map(|i| (0..50).map(move |j| (i as f32 * 0.04, j as f32 * 0.04))) {
                match s.p.rig.pick(foot.x + i * u, foot.y - j * u) {
                    Some((Region::Back, ..)) => back.push(Vec2::new(i, j)),
                    Some((Region::Butt, ..)) => butt.push(Vec2::new(i, j)),
                    _ => {}
                }
            }
            println!("turned by {yaw}: {} spots of the back, {} of the bottom", back.len(), butt.len());
            if yaw == 0.0 {
                assert!(back.is_empty() && butt.is_empty());
                continue;
            }
            let share = back.len() as f32 / (back.len() + butt.len()) as f32;
            assert!(share > 0.40 && share < 0.60, "turned by {yaw}, {share:.2} of its rear is its back");
            let mut rings = [&back, &butt].map(|all| {
                let mid = all.iter().sum::<Vec2>() / all.len() as f32;
                let at = all.iter().filter(|p| yaw != PI || p.x > 0.35).min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid))).unwrap();
                let mut s = Play::new(1, yaw);
                s.take(at.x, at.y);
                s.run(0.3);
                s.up();
                s.p.soft.ring().unwrap().hz
            });
            rings.sort_by(f32::total_cmp);
            assert!(rings[1] > rings[0] * 1.04, "turned by {yaw}, back and bottom ring with {rings:?} a second");
        }
    }

    /// Drawn as far as it goes, any way, the flesh is nowhere turned inside out, and the spot itself goes all of the way.
    #[test]
    fn it_never_folds() {
        for (r, bed) in [Region::CheekL, Region::Belly, Region::Head, Region::Back, Region::Butt].into_iter().flat_map(|r| [(r, false), (r, true)]) {
            let feel = if bed { Feel::default().in_bed() } else { Feel::default() };
            let c = look::NODES[own(r)].0;
            let out = gradient(&look::skin, c);
            let at = c - out * look::skin(c);
            let around = |n: i32| (0..n * n * n).map(move |i| Vec3::new((i % n) as f32, (i / n % n) as f32, (i / n / n) as f32) / (n - 1) as f32 * 2.0 - 1.0);
            for way in around(3).filter_map(Vec3::try_normalize) {
                let pull = way * room(r, at, out, way) * feel.reach(r);
                let l = Lump::new(r, at, out, pull, flesh(r).size, 0.0, bed).dough(flesh(r).size, 1.0);
                // (A body does not go down to its feet all of the way.)
                let there = (l.give(at) - pull) * if l.sag > 0.0 { Vec3::new(1.0, 0.0, 1.0) } else { Vec3::ONE };
                assert!(there.length() < 1e-3 + 0.1 * l.sag, "{r:?}: the spot goes {} and not {pull}", l.give(at));
                // The skin, and what is close under it.
                for s in around(17).map(|v| v * Vec3::new(0.9, 1.0, 0.9) + Vec3::Y).filter(|s| (-0.12..0.02).contains(&look::skin(*s))) {
                    let d = |v: Vec3| (l.give(s + v * 1e-2) - l.give(s - v * 1e-2)) / 2e-2 + v;
                    let j = Mat3::from_cols(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).determinant();
                    assert!(j > 0.15, "{r:?} (in bed: {bed}) folded at {s} by {pull}: {j}");
                }
            }
        }
    }

    /// Drawn out all the way and let go, flesh is quiet again after a second. Only tuft and tail wag on.
    #[test]
    fn it_does_not_wobble_for_ever() {
        for r in [Region::CheekL, Region::Belly, Region::Head, Region::Back, Region::WingL, Region::Beak, Region::FootL] {
            let mut s = Soft::default();
            s.grab(r, Vec3::ZERO, Vec3::X);
            if let Some(p) = s.held() {
                p.pull.x = Vec3::Y * flesh(r).reach;
            }
            s.let_go(Vec3::ZERO);
            for _ in 0..60 {
                s.step(1.0 / 60.0, &[Vec3::ZERO; NODES], Vec3::ZERO);
            }
            let left = s.pinches.iter().map(|p| p.pull.x.length()).fold(0.0, f32::max);
            assert!(left < 0.02, "{r:?} is still {left} off");
        }
    }

    /// The exact solution does not care how the time is cut up.
    #[test]
    fn long_steps_are_as_good_as_short_ones() {
        for t in [tone(3.6, 0.15), tone(7.0, 1.0), tone(1.2, 0.05)] {
            let (mut a, mut b) = (Spring { x: Vec3::X, v: Vec3::Y * 9.0 }, Spring { x: Vec3::X, v: Vec3::Y * 9.0 });
            a.step(Vec3::Z, t, 0.5);
            for _ in 0..72 {
                b.step(Vec3::Z, t, 0.5 / 72.0);
            }
            assert!((a.x - b.x).length() < 1e-3 && (a.v - b.v).length() < 2e-2, "{a:?} {b:?}");
        }
    }

    /// Low spirits make it limp and slow, sleep makes dough of it.
    #[test]
    fn its_mood_is_in_its_flesh() {
        let t = |spirit, asleep| Feel::of(JELLY, spirit, asleep).tone(flesh(Region::CheekL).tone);
        let (sad, plain, glad, sleepy) = (t(0.55, false), t(0.9, false), t(1.1, false), t(0.9, true));
        assert!(sad.damp > plain.damp + 0.1 && plain.damp > glad.damp && sleepy.damp >= 0.5);
        assert!(sad.hz < plain.hz && sleepy.hz < sad.hz);
        // Trained it is as firm as the firmest there is to choose, washed as soft as the softest; and half way it is between them.
        let by = |by| Feel::of(JELLY, 0.9, false).firmer(by);
        for (n, k) in [(0, -1.0), (JELLY, 0.0), (2, 1.0)] {
            let (a, b) = (Feel::of(n, 0.9, false), by(k));
            assert!((a.pace - b.pace).abs() + (a.sticky - b.sticky).abs() + (a.sway - b.sway).abs() < 1e-5, "{n}: {a:?} {b:?}");
        }
        assert!(by(0.5).pace > by(0.0).pace && by(0.5).pace < by(1.0).pace && by(-0.5).pace < by(0.0).pace);
    }
}
