//! The face, painted straight onto the skin: it goes along when the cheek is pulled.
//!
//! An eye is one blob of ink with one smooth outline (`Slit`), however far its lids are open and whichever way they
//! lean: its middle line bends, its height shrinks, its ends stay round, and shut it is the stroke of a brush. Nothing is
//! ever cut out of it. So every mixture of two faces is a clean eye too, and nothing can splinter.
//!
//! What a whole face looks like when it is glad or sleepy or cross is in mien.rs.
use crate::look::Colours;
use crate::util::{lerp, smooth_inlined as smooth};
use glam::{Vec2, Vec3};

/// How an eye is drawn. All but `Plain` replace the eye by a sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
    #[default]
    Plain,
    /// Squeezed shut: > <
    Squeeze,
    /// Dizzy.
    Spiral,
    Heart,
}

/// One eye. The lids are two arcs: `upper` 1 and `lower` 1 is wide open, `upper` -0.74 a sleeping line ∪,
/// `lower` -0.74 a laughing arch ∩; both at -0.1 or so meet in the middle, as in a blink. More than 1 is startled.
/// A sign has lids as well: it opens out of a line, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub upper: f32,
    pub lower: f32,
    pub size: f32,
    /// Lids that have come over the eye hang at its outer corner (+, sad) or at its inner one (-, cross); radians.
    /// A spiral is turned by it.
    pub tilt: f32,
    pub style: Style,
}

impl Eye {
    pub const OPEN: Eye = Eye { upper: 1.0, lower: 1.0, size: 1.0, tilt: 0.0, style: Style::Plain };
    /// Laughing: ∩
    pub const HAPPY: Eye = Eye { lower: -0.74, ..Eye::OPEN };
    /// Shut in peace: ∪
    pub const ASLEEP: Eye = Eye { upper: -0.74, ..Eye::OPEN };
    /// Can hardly be kept open: the lid hangs down over most of it, and lower still at the outer corner. (Flat it would be disdain.)
    pub const SLEEPY: Eye = Eye { upper: -0.08, lower: 0.76, tilt: 0.29, ..Eye::OPEN };
    /// Large still, or it would be tired: only the outer corners of the lids hang.
    pub const SAD: Eye = Eye { upper: 0.80, lower: 0.94, tilt: 0.60, ..Eye::OPEN };
    pub const SQUEEZE: Eye = Eye { style: Style::Squeeze, ..Eye::OPEN };
    pub const DIZZY: Eye = Eye { style: Style::Spiral, ..Eye::OPEN };
    pub const HEART: Eye = Eye { style: Style::Heart, ..Eye::OPEN };

    /// How far it is open: 1 as usual, 0 shut.
    pub fn open(&self) -> f32 {
        (self.upper + self.lower) * 0.5
    }
    /// Shut as in a blink, about where it looked out last.
    pub fn shut(self) -> Eye {
        let at = lerp(self.upper, -self.lower, 0.57);
        Eye { upper: at, lower: -at, ..self }
    }
    /// The plain line that every eye can shut to: here one kind of eye may turn into another, and nobody sees it.
    pub fn line(self) -> Eye {
        let at = if self.style == Style::Plain { -0.14 } else { 0.0 };
        Eye { upper: at, lower: -at, tilt: if self.style == Style::Plain { 0.0 } else { self.tilt }, ..self }
    }
    /// Between two eyes. An eye never turns into a sign from one picture to the next: it shuts first (up to the middle
    /// of the way), and the other one opens.
    pub fn mix(self, o: Eye, t: f32) -> Eye {
        let to = |a: Eye, b: Eye, t: f32| Eye {
            upper: lerp(a.upper, b.upper, t),
            lower: lerp(a.lower, b.lower, t),
            tilt: lerp(a.tilt, b.tilt, t),
            ..a
        };
        let e = if self.style == o.style {
            to(self, o, t)
        } else if t < 0.5 {
            to(self, self.line(), t * 2.0)
        } else {
            to(o, o.line(), 2.0 - t * 2.0)
        };
        Eye { size: lerp(self.size, o.size, t), ..e }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// 0: on the right side of the picture, 1: on the left.
    pub eye: [Eye; 2],
    /// Where it looks: right and up in the picture, -1 to 1.
    pub look: [f32; 2],
    /// Cross-eyed: both eyes turn in, to something on its own beak. 1 is as far as `look` goes; 3 is silly.
    pub cross: f32,
    pub blush: f32,
    /// Corners of the beak: 1 up, -1 down.
    pub smile: f32,
    /// Eyebrows: how strong they are drawn (0 none), and their inner ends up (+, worried) or down (-, cross).
    pub brow: f32,
    pub worry: f32,
    /// How large its pupils are: 1 as usual, 0.6 in a fright, 1.3 when it is fond of what it sees.
    pub pupil: f32,
    /// Water in its eyes, 0 to 1.
    pub tears: f32,
    /// The tongue hangs out over the lip, 0 to 1.
    pub tongue: f32,
    /// The beak is drawn to one side: to the right of the picture (+) or to the left.
    pub wry: f32,
    /// How heavy with sleep its lids are, 0 to 1: then the fold is seen that such a lid hangs from.
    pub heavy: f32,
    /// Its beak drawn in from both sides, 0 to 1: open as well, that is a round "oh".
    pub purse: f32,
}

impl Face {
    /// At rest it smiles a little.
    pub const CALM: Face = Face {
        eye: [Eye::OPEN; 2],
        look: [0.0; 2],
        cross: 0.0,
        blush: 0.7,
        smile: 0.42,
        brow: 0.0,
        worry: 0.0,
        pupil: 1.0,
        tears: 0.0,
        tongue: 0.0,
        wry: 0.0,
        heavy: 0.0,
        purse: 0.0,
    };

    pub const fn both(eye: Eye) -> Face {
        Face { eye: [eye; 2], ..Face::CALM }
    }
    /// Where one eye looks. `side`: 1 for the eye on the right of the picture, -1 for the other.
    pub fn gaze(&self, side: f32) -> [f32; 2] {
        [self.look[0] - side * self.cross, self.look[1]]
    }
    pub fn mix(&self, o: &Face, t: f32) -> Face {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Face {
            eye: [self.eye[0].mix(o.eye[0], t), self.eye[1].mix(o.eye[1], t)],
            look: [f(self.look[0], o.look[0]), f(self.look[1], o.look[1])],
            cross: f(self.cross, o.cross),
            blush: f(self.blush, o.blush),
            smile: f(self.smile, o.smile),
            brow: f(self.brow, o.brow),
            worry: f(self.worry, o.worry),
            pupil: f(self.pupil, o.pupil),
            tears: f(self.tears, o.tears),
            tongue: f(self.tongue, o.tongue),
            wry: f(self.wry, o.wry),
            heavy: f(self.heavy, o.heavy),
            purse: f(self.purse, o.purse),
        }
    }
}

impl Default for Face {
    fn default() -> Self {
        Face::CALM
    }
}

/// Where a feature sits on the skin.
#[derive(Clone, Copy, Debug, Default)]
pub struct Patch {
    pub c: Vec3,
    pub t: Vec3,
    pub b: Vec3,
}

impl Patch {
    pub fn on(c: Vec3, n: Vec3) -> Self {
        let t = Vec3::Y.cross(n).normalize();
        Patch { c, t, b: n.cross(t).normalize() }
    }
    #[inline(always)]
    pub fn at(&self, p: Vec3) -> (f32, f32) {
        let d = p - self.c;
        (d.dot(self.t), d.dot(self.b))
    }
}

/// How the skin around an eye is seen just now: turned away, squashed, drawn long.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    /// From a spot of the skin at rest to a spot of the eye. An eye gives less than the flesh around it.
    own: [f32; 3],
    /// How much a value changes from one pixel to the next: the square of that is m0 gu² + 2 m1 gu gv + m2 gv²,
    /// if it changes by gu to the right and gv upwards on the eye.
    m: [f32; 3],
    /// Fingers bend the skin like a spoon, and an eye that went along would be a drop or a bean. It may be drawn long and
    /// slant, but it stays an oval: so much farther along the patch each of twelve spots looks for its piece of it.
    bent: Option<[[Vec2; 3]; 4]>,
}

/// These twelve lie so far aside, and at these heights: three rows all over the eye, and one where the brow is.
const ASIDE: f32 = 0.12;
const ROWS: [f32; 4] = [-0.13, 0.03, 0.19, 0.26];

impl Lens {
    /// Seen straight on, at so many pixels per unit.
    pub fn flat(unit: f32) -> Lens {
        let k = 1.0 / (unit * unit);
        Lens { own: [1.0, 0.0, 1.0], m: [k, 0.0, k], bent: None }
    }
    /// `seen`: where a spot of the patch (right, up) is now, in units: right, up, near.
    pub fn fit(seen: impl Fn(Vec2) -> Vec3, unit: f32) -> Lens {
        let spots: [[Vec3; 3]; 4] = std::array::from_fn(|j| std::array::from_fn(|i| seen(Vec2::new((i as f32 - 1.0) * ASIDE, ROWS[j]))));
        // The straight map that comes closest to what happened to the eye: what a step to the right and a step up became.
        let (tall, mut o, mut r, mut s) = (ROWS[1] - ROWS[0], Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        for (i, j) in (0..9).map(|k| (k % 3, k / 3)) {
            let (p, x, y) = (spots[j][i], i as f32 - 1.0, j as f32 - 1.0);
            (o, r, s) = (o + p / 9.0, r + p * (x / (6.0 * ASIDE)), s + p * (y / (6.0 * tall)));
        }
        // What is left when that is taken away, brought back to the patch. Seen from the side nobody can tell.
        let (a, b) = (r.truncate(), s.truncate());
        let turn = a.perp_dot(b);
        let front = smooth(0.20, 0.35, turn / (r.length() * s.length()));
        let bent = (front > 0.0).then(|| std::array::from_fn(|j| std::array::from_fn(|i| {
            let e = (spots[j][i] - o - r * ((i as f32 - 1.0) * ASIDE) - s * (ROWS[j] - ROWS[1])).truncate();
            Vec2::new(e.perp_dot(b), a.perp_dot(e)) * (front / turn)
        })));
        // (A third of a pixel is nothing: the lens of the camera alone does as much.)
        let bent = bent.filter(|b: &[[Vec2; 3]; 4]| b.iter().flatten().any(|d| d.length() * unit > 0.3));
        // How long it was drawn, along which two directions.
        let (e, f, g) = (r.dot(r), r.dot(s), s.dot(s));
        let (mean, half) = ((e + g) * 0.5, (((e - g) * 0.5).powi(2) + f * f).sqrt());
        let (long, short) = ((mean + half).sqrt(), (mean - half).max(1e-4).sqrt());
        let d = if half < 1e-5 { Vec2::X } else if e > g { Vec2::new(mean + half - g, f) } else { Vec2::new(f, mean + half - e) }.normalize_or(Vec2::X);
        let (l, m) = (long / long.clamp(LEAST, MOST), short / short.clamp(LEAST, MOST));
        let own = [l * d.x * d.x + m * d.y * d.y, (l - m) * d.x * d.y, l * d.y * d.y + m * d.x * d.x];
        // A pixel, brought back to the patch, and on to the eye.
        let (r, s) = (Vec2::new(r.x, r.y) * unit, Vec2::new(s.x, s.y) * unit);
        let k = 1.0 / (r.perp_dot(s).powi(2)).max(1e-4 * unit * unit);
        let i = [s.dot(s) * k, -r.dot(s) * k, r.dot(r) * k];
        let row = |x: f32, y: f32| [i[0] * x + i[1] * y, i[1] * x + i[2] * y];
        let (u, v) = (row(own[0], own[1]), row(own[1], own[2]));
        Lens { own, bent, m: [own[0] * u[0] + own[1] * u[1], own[1] * u[0] + own[2] * u[1], own[1] * v[0] + own[2] * v[1]] }
    }
    /// How far a spot of the patch has been pushed aside, beyond what the straight map tells.
    #[inline(always)]
    fn bend(&self, u: f32, v: f32) -> Vec2 {
        if let Some(b) = &self.bent {
            // A smooth surface through all of them, and a little beyond.
            let three = |x: f32| [x * (x - 1.0) * 0.5, 1.0 - x * x, x * (x + 1.0) * 0.5];
            let x = (u / ASIDE).clamp(-1.4, 1.4);
            let row = |b: &[Vec2; 3]| { let x = three(x); b[0] * x[0] + b[1] * x[1] + b[2] * x[2] };
            let d = if v < ROWS[2] {
                let y = three(((v - ROWS[1]) / (ROWS[1] - ROWS[0])).max(-1.4));
                row(&b[0]) * y[0] + row(&b[1]) * y[1] + row(&b[2]) * y[2]
            } else {
                row(&b[2]).lerp(row(&b[3]), ((v - ROWS[2]) / (ROWS[3] - ROWS[2])).min(1.0))
            };
            // Nobody asks for paint beyond `REACH`: the eye must not get there.
            return Vec2::new(d.x.clamp(0.035 * x - 0.06, 0.035 * x + 0.06), d.y.clamp(-0.07, 0.07));
        }
        Vec2::ZERO
    }
    /// From a spot of the patch to the spot of the eye that is seen there.
    #[inline(always)]
    fn spot(&self, u: f32, v: f32) -> Vec2 {
        let (p, o) = (Vec2::new(u, v) + self.bend(u, v), &self.own);
        Vec2::new(o[0] * p.x + o[1] * p.y, o[1] * p.x + o[2] * p.y)
    }
    /// The box on the patch that shows a box of an eye: its lower left and its upper right.
    fn back(&self, low: Vec2, high: Vec2) -> [Vec2; 2] {
        let [a, b, c] = self.own;
        let k = 1.0 / (a * c - b * b).max(1e-3);
        let (mid, half) = ((low + high) * 0.5, (high - low) * 0.5);
        let mid = Vec2::new(c * mid.x - b * mid.y, a * mid.y - b * mid.x) * k;
        let half = Vec2::new(c * half.x + b.abs() * half.y, a * half.y + b.abs() * half.x) * k;
        let (mut least, mut most) = (Vec2::ZERO, Vec2::ZERO);
        if self.bent.is_some() {
            // Between these spots it is bent by hardly more.
            let edge = Vec2::splat(0.005);
            (least, most) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
            for (i, j) in (0..49).map(|n| (n % 7, n / 7)) {
                let d = self.bend(REACH[0] * (i as f32 / 3.0 - 1.0), 0.25 * (j as f32 / 3.0 - 1.0));
                (least, most) = (least.min(d - edge), most.max(d + edge));
            }
        }
        [mid - half - most, mid + half - least]
    }
    /// The same, only smaller if it must be, until this box of an eye is seen within `REACH`. An eye does not shrink with the
    /// duck (`LEAST`), but on one that is no larger than a chick there is not so much skin around it: it would be cut off.
    fn whole(self, low: Vec2, high: Vec2) -> Lens {
        let [a, b] = Lens { bent: None, ..self }.back(low, high);
        let more = (a.abs().max(b.abs()) / (Vec2::from(REACH) - 0.005)).max_element().max(1.0);
        Lens { own: self.own.map(|v| v * more), m: self.m.map(|v| v * more * more), ..self }
    }
    /// How far apart two of them show the same spot of an eye, at most.
    fn off(&self, o: &Lens) -> f32 {
        let apart = |u: f32, v: f32| (self.spot(u, v) - o.spot(u, v)).length();
        ROWS.iter().flat_map(|v| [-ASIDE, 0.0, ASIDE].map(|u| apart(u, *v))).fold(0.0, f32::max)
    }
    /// How much of a pixel is covered: `d` is above 0 inside, and grows by (gu, gv).
    #[inline(always)]
    fn cover(&self, d: f32, gu: f32, gv: f32) -> f32 {
        let step = self.m[0] * gu * gu + 2.0 * self.m[1] * gu * gv + self.m[2] * gv * gv;
        (d / step.max(1e-9).sqrt() + 0.5).clamp(0.0, 1.0)
    }
}
/// An eye is never drawn longer nor pressed flatter than this, whatever happens to the skin.
const MOST: f32 = 1.30;
const LEAST: f32 = 0.74;

/// A dab of paint on the skin: its colour as it is seen (no light changes it any more), and how much it covers.
pub type Dab = (Vec3, f32);
const NONE: Dab = (Vec3::ZERO, 0.0);

/// Half the width and height of a wide open eye.
pub const EYE_W: f32 = 0.112;
pub const EYE_H: f32 = 0.131;
/// Where the paint of a face is, seen from the middle of an eye: left, right, lowest, highest. The eye as it is most of
/// the time, and its brow; who goes beyond that says so (`Sight::roams`). The larger these are, the longer a picture takes.
pub const EYE: [f32; 4] = [-0.178, 0.178, -0.185, 0.185];
pub const BROW: [f32; 4] = [-0.09, 0.09, 0.09, 0.29];
/// Farther away than this (half the width, half the height) nothing is ever painted, however wide with fright, in tears
/// or pulled about an eye is.
pub const REACH: [f32; 2] = [0.195, 0.34];
/// Half as thick as the line of a shut eye.
const STROKE: f32 = 0.0215;
/// How high over the rim of a heavy lid the fold is that it hangs from.
const FOLD: f32 = 0.055;

/// What is open between two lids.
#[derive(Clone, Copy, Default)]
struct Slit {
    /// Half its width, and how much narrower it is above than below.
    w: f32,
    egg: f32,
    /// Its middle line: how high in the middle, how much lower at both ends (as x² and x⁴: then the rim across from the
    /// lid stays where it was, and the corners are round), how much higher at the right one.
    mid: f32,
    bow: [f32; 2],
    lean: f32,
    /// Half its height: in the middle, how much less at both ends (a part of it), how much more at the right one.
    h: f32,
    thin: f32,
    wedge: f32,
    /// How much of its half width the round ends take: all of it, and it is an oval.
    cap: f32,
}

impl Slit {
    /// How high its lower and its upper rim are at a place from end to end (-1 to 1).
    fn rims(&self, q: f32) -> [f32; 2] {
        let q2 = q * q;
        let mid = self.mid - (self.bow[0] + self.bow[1] * q2) * q2 + self.lean * q;
        let h = (self.h * (1.0 - self.thin * q2) + self.wedge * q).max(self.h * 0.12);
        [mid - h, mid + h]
    }
    /// Below 1 inside, 1 at the rim; and how that grows to the right and upwards.
    #[inline(always)]
    fn at(&self, u: f32, v: f32) -> (f32, f32, f32) {
        let w = 1.0 / (self.w * (1.0 - self.egg * v.clamp(-EYE_H, EYE_H)));
        let x = u * w;
        let end = (x.abs() - 1.0 + self.cap).max(0.0) / self.cap;
        let q = x.clamp(-1.1, 1.1);
        let q2 = q * q;
        let [b, c] = [self.bow[0], self.bow[1] * q2];
        let h = self.h * (1.0 - self.thin * q2) + self.wedge * q;
        let k = 1.0 / h.max(self.h * 0.12);
        let y = (v - self.mid + (b + c) * q2 - self.lean * q) * k;
        let r = (end * end + y * y).sqrt();
        let i = 1.0 / r.max(1e-3);
        let dy = ((2.0 * b + 4.0 * c) * q - self.lean + y * (2.0 * self.h * self.thin * q - self.wedge)) * k;
        (r, (end / self.cap * x.signum() + y * dy) * w * i, y * k * i)
    }
}

/// How far a spot is from a line between two points, and which way.
#[inline(always)]
fn segment(p: Vec2, a: Vec2, b: Vec2) -> (f32, Vec2, f32) {
    let l = b - a;
    let h = ((p - a).dot(l) / l.length_squared().max(1e-9)).clamp(0.0, 1.0);
    let d = p - a - l * h;
    let n = d.length();
    (n, d / n.max(1e-6), h)
}

/// One eye, ready to be painted: all that is the same for every pixel of it.
#[derive(Clone, Copy)]
struct Ready {
    lens: Lens,
    style: Style,
    /// Its middle, and the box around all of it, seen from there: from its lower left to its upper right.
    at: Vec2,
    room: [Vec2; 2],
    slit: Slit,
    /// Half the size of the ball behind the lids.
    size: Vec2,
    /// Where on it the pupil is, and how large.
    pupil: (Vec2, f32),
    /// Where on it the iris is and how large, in sizes of the ball: it covers all of it, unless the eye looks far to one
    /// side, or is wide with fright.
    iris: (Vec2, f32),
    /// How warm the light at its bottom is, and how high it reaches.
    warm: f32,
    glow: f32,
    /// Water at the lower lid, and a tear: how much of the one, where and how large the other.
    well: f32,
    tear: (Vec2, f32),
    /// The window in its eye: middle, half its size.
    glint: (Vec2, Vec2),
    /// The second one is a moon in the corner across from the window: middle, size, how bright.
    moon: (Vec2, f32, f32),
    /// How much is seen of the fold over the eye, and of the shadow under its lid.
    heavy: f32,
    side: f32,
    /// A sign: how far it has opened.
    there: f32,
    turn: f32,
    /// Its eyebrow: from, to, how thick, how strong.
    brow: (Vec2, Vec2, [f32; 2], f32),
}

/// Both eyes and their brows, ready to be painted.
#[derive(Clone, Copy)]
pub struct Sight {
    eyes: [Ready; 2],
}

impl Default for Sight {
    fn default() -> Self {
        // One copy of `new` is enough: as in `Mesh::tube`.
        Sight::new(&std::hint::black_box(Face::CALM), [Lens::flat(100.0); 2])
    }
}

impl Sight {
    #[inline(never)]
    pub fn new(f: &Face, lens: [Lens; 2]) -> Sight {
        Sight { eyes: [0, 1].map(|i| Ready::new(f, i, lens[i])) }
    }
    /// What an eye (0 on the right side of the picture) paints over a spot of its patch: `u` to the right, `v` up.
    #[inline(always)]
    pub fn at(&self, i: usize, u: f32, v: f32, k: &Colours) -> Dab {
        self.eyes[i].at(u, v, k)
    }
    /// The boxes around an eye as it is now and around its brow, if there is one: left, right, lowest, highest.
    pub fn places(&self, i: usize) -> [Option<[f32; 4]>; 2] {
        self.eyes[i].places().map(|b| b.map(|[low, high]| [low.x, high.x, low.y, high.y]))
    }
    /// Does this eye, or its brow, go beyond `EYE` and `BROW`?
    pub fn roams(&self, i: usize) -> bool {
        self.eyes[i].roams()
    }
    /// For each side how far the paint of the eye, and that of its brow, is from where it was in another picture. A colour
    /// that has changed altogether counts as `hue`.
    pub fn moved(&self, was: &Sight, hue: f32) -> [[f32; 2]; 2] {
        [0, 1].map(|i| self.eyes[i].moved(&was.eyes[i], hue))
    }
}

impl Ready {
    fn new(f: &Face, i: usize, lens: Lens) -> Ready {
        let e = &f.eye[i];
        let side = if i == 0 { 1.0 } else { -1.0 };
        let look = Vec2::from(f.gaze(side)).clamp_length_max(1.15);
        let ball = Vec2::new(EYE_W, EYE_H) * e.size;
        // Lids go along with the eye: looking down they sink, looking up they lift.
        let sink = if look.y < 0.0 { 0.34 } else { 0.08 } * look.y * smooth(0.2, 0.8, e.upper);
        let (upper, lower) = (e.upper + sink, e.lower - 0.06 * look.y * smooth(0.2, 0.8, e.lower));
        let open = ((upper + lower) * 0.5).clamp(0.0, 1.25);
        let bend = (upper - lower) * 0.5;
        let shut = smooth(0.46, 0.13, open);
        let stroke = STROKE * e.size;
        let h = (open * ball.y).max(stroke);
        // Lids that hang over the eye lean; what is still wide open does not.
        let (over, under) = (smooth(1.0, 0.45, upper), smooth(1.0, 0.45, lower));
        let both = over.max(under);
        let (over, under) = (lerp(over, both, shut), lerp(under, both, shut));
        let w = ball.x * (1.0 + 0.10 * shut);
        let slope = -side * e.tilt * w;
        // Nearly shut, the ends come along with the lid, so that no horns are left standing beside it. A shut eye sags.
        let bow = bend * ball.y * lerp(0.94, 0.54, smooth(0.66, 0.28, open)) - 0.13 * ball.y * shut * smooth(0.6, 0.0, bend.abs());
        let flat = if bend < 0.0 { smooth(0.80, 0.34, open) } else { smooth(0.62, 0.22, open) };
        // The rim of a lid that hangs over the eye, or down at its outer corner, goes around the ball: no straight cut.
        let arc = lerp(0.36, 0.50, f.heavy) * smooth(0.15, 0.50, -bend).max(0.45 * smooth(0.30, 0.60, e.tilt) * over) * (1.0 - shut);
        let slit = Slit {
            w,
            egg: 0.055 / ball.y * (1.0 - shut),
            mid: bend * ball.y * lerp(1.0, 0.72, shut),
            bow: [bow * lerp(0.60, 1.0, flat) + arc * 0.62 * h, bow * 0.32 * (1.0 - flat)],
            lean: slope * (over + under) * 0.5,
            h,
            thin: 0.40 * shut + arc,
            wedge: slope * (over - under) * 0.5,
            cap: (1.55 * h / w).clamp(0.24, 1.0),
        };
        // What opens wide grows away from the beak; eyes that are crossed more and more come ever closer to each other.
        let silly = if e.style == Style::Plain { (f.cross - 1.0).clamp(0.0, 2.0) } else { 0.0 };
        // Nobody paints beyond `REACH`: what is large already wanders less.
        let most = (REACH[0] - 0.013 - if e.style == Style::Plain { w } else { ball.x * 1.2 }).max(0.0);
        let aside = look.x * 0.026 + side * (0.10 * (ball.x - EYE_W) - 0.010 * silly);
        let at = Vec2::new(aside.clamp(-most, most), look.y * 0.022 + 0.45 * (ball.y - EYE_H));
        let far = look * (0.22 + 0.26 * look.length_squared().min(1.0));
        let pupil = Vec2::new(far.x - side * 0.05, far.y * 0.9);
        // Eyes that are fond of something shine more; in a fright only a spark is left.
        let shine = lerp(0.52, 1.0, smooth(0.45, 1.0, f.pupil)) + 0.35 * (f.pupil - 1.0).clamp(0.0, 0.5);
        // Under a lid that hangs low there is less light to catch. About to fall asleep it catches none: with a light in it an
        // eye looks at somebody.
        let dull = lerp(1.0, 0.62, smooth(0.85, 0.35, upper)) * (1.0 - smooth(0.85, 1.0, f.heavy) * smooth(0.6, 0.1, upper));
        let big = lerp(0.36, 1.0, smooth(0.16, 0.95, open)) * smooth(0.27, 0.42, open) * shine * dull;
        let wet = f.tears * smooth(0.45, 0.80, open);
        let tear = {
            let end = lerp(0.62, 1.04, shut);
            let low = slit.mid - bow * end * end - h * lerp(0.80, 0.0, shut) - slope * end * side * 0.5;
            (Vec2::new(side * end * w, low - 0.018), 0.032 * smooth(0.35, 0.9, f.tears))
        };
        let glint = (
            Vec2::new((-0.29 + look.x * 0.12) * ball.x * lerp(0.6, 1.0, open.min(1.0)), slit.mid + h * 0.36 + look.y * 0.08 * h),
            Vec2::new(ball.x * 0.36 * big, (ball.x * 0.44 * big).min(h * 0.52)),
        );
        let moon = (Vec2::new((0.30 + look.x * 0.14) * ball.x, slit.mid - h * 0.40 + look.y * 0.10 * ball.y), ball.x * 0.27 * smooth(0.20, 0.95, open), smooth(0.58, 0.80, open));
        let style = e.style;
        let there = open.min(1.0);
        let heavy = f.heavy * smooth(0.10, 0.40, -bend) * smooth(0.08, 0.22, open);
        let mut room = [ball * -1.25, ball * 1.25];
        if style == Style::Plain {
            let (rims, fall) = ([-0.8, -0.3, 0.3, 0.8].map(|q| slit.rims(q)), Vec2::splat(tear.1));
            let low = rims.iter().fold(f32::MAX, |m, r| m.min(r[0]));
            let high = rims.iter().fold(f32::MIN, |m, r| m.max(r[1])) + if heavy > 0.0 { FOLD } else { 0.0 };
            room = [Vec2::new(-1.06 * w, low), Vec2::new(1.06 * w, high)];
            if tear.1 > 0.0 {
                room = [room[0].min(tear.0 - fall), room[1].max(tear.0 + fall)];
            }
        }
        let lens = lens.whole(at + room[0], at + room[1]);
        let mut brow = brow(f, i, look, &lens);
        // A brow that has no room left is not cut off, it goes.
        let top = (at.y + brow.0.y.max(brow.1.y) + brow.2[0] + brow.2[1]) / lens.own[2];
        brow.3 *= smooth(REACH[1] + 0.025, REACH[1] - 0.005, top);
        Ready {
            lens,
            style,
            at,
            room: [room[0] - Vec2::splat(0.02), room[1] + Vec2::splat(0.02)],
            slit,
            size: ball,
            pupil: (pupil * ball, 0.52 * f.pupil * ball.x),
            iris: (far, 1.10 - 0.37 * smooth(0.72, 0.52, f.pupil)),
            warm: 1.0 - shut,
            glow: 0.42 + 0.7 * (1.0 - f.pupil).clamp(0.0, 0.5),
            well: 0.044 * smooth(0.2, 1.0, wet),
            tear,
            glint,
            moon,
            heavy,
            side,
            there,
            turn: e.tilt,
            brow,
        }
    }

    fn roams(&self) -> bool {
        let out = |b: Option<[Vec2; 2]>, place: [f32; 4]| b.is_some_and(|[low, high]| low.x < place[0] || high.x > place[1] || low.y < place[2] || high.y > place[3]);
        let [eye, brow] = self.places();
        self.lens.bent.is_some() || out(eye, EYE) || out(brow, BROW)
    }

    fn places(&self) -> [Option<[Vec2; 2]>; 2] {
        let (from, to, [thick, arch], much) = self.brow;
        let edge = Vec2::new(thick, thick + arch.abs()) + 0.008;
        let brow = (much > 0.0).then(|| self.lens.back(self.at + from.min(to) - edge, self.at + from.max(to) + edge));
        [Some(self.lens.back(self.at + self.room[0], self.at + self.room[1])), brow]
    }

    fn moved(&self, o: &Ready, hue: f32) -> [f32; 2] {
        // Written out in full: whoever gives an eye something new is reminded to say here how far that moves.
        let Ready { lens, style, at, room: _, slit, size, pupil, iris, warm, glow, well, tear, glint, moon, heavy, side: _, there, turn, brow } = *self;
        let to = |a: Vec2, b: Vec2, r: f32, s: f32| (a - b).length() + (r - s).abs();
        let all = lens.off(&o.lens) + (at - o.at).length();
        let eye = if style != o.style {
            hue
        } else if style != Style::Plain {
            let turn = if style == Style::Spiral { turn - o.turn } else { 0.0 };
            to(size, o.size, there * size.y, o.there * size.y) + turn.abs() * size.x
        } else {
            let rims = [-0.8, 0.0, 0.8].map(|q| {
                let (a, b) = (slit.rims(q), o.slit.rims(q));
                (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
            });
            let inside = [
                (slit.w - o.slit.w).abs(),
                to(pupil.0, o.pupil.0, pupil.1, o.pupil.1),
                to(iris.0 * size, o.iris.0 * o.size, iris.1 * size.y, o.iris.1 * o.size.y),
                to(glint.0, o.glint.0, glint.1.y, o.glint.1.y),
                to(moon.0, o.moon.0, moon.1, o.moon.1),
                to(tear.0, o.tear.0, tear.1, o.tear.1),
                (well - o.well).abs(),
                (glow - o.glow).abs() * size.y,
            ];
            let colour = (warm - o.warm).abs() + (moon.2 - o.moon.2).abs() + (heavy - o.heavy).abs();
            rims.into_iter().chain(inside).fold(0.0, f32::max) + colour * hue
        };
        let brow = if brow.3 + o.brow.3 > 0.0 {
            let ([thick, arch], [was, bent]) = (brow.2, o.brow.2);
            to(brow.0, o.brow.0, thick, was).max((brow.1 - o.brow.1).length()) + (arch - bent).abs() + (brow.3 - o.brow.3).abs() * hue + all
        } else {
            0.0
        };
        [eye + all, brow]
    }

    #[inline(always)]
    fn at(&self, u: f32, v: f32, k: &Colours) -> Dab {
        let p = self.lens.spot(u, v) - self.at;
        let [low, high] = self.room;
        if p.x > low.x && p.x < high.x && p.y > low.y && p.y < high.y {
            let dab = if self.style == Style::Plain { self.plain(p, k) } else { self.sign(p, k) };
            if dab.1 > 0.0 {
                return dab;
            }
        }
        // Few faces have brows.
        if self.brow.3 > 0.0 && p.y > 0.0 { self.stroke(p, k) } else { NONE }
    }

    #[inline(always)]
    fn plain(&self, p: Vec2, k: &Colours) -> Dab {
        let eye = self.ball(p, k);
        if self.tear.1 < 1e-3 {
            return eye;
        }
        let drop = self.drop(p, k);
        let all = drop.1 + eye.1 * (1.0 - drop.1);
        (eye.0.lerp(drop.0, drop.1 / all.max(1e-4)), all)
    }

    /// A tear hangs at the lid: round below, pointed above.
    fn drop(&self, p: Vec2, k: &Colours) -> Dab {
        let (c, s) = self.tear;
        let q = (p - c) / s;
        let n = Vec2::new(q.x / (1.0 - 0.40 * q.y.clamp(0.0, 1.5)), if q.y > 0.0 { q.y * 0.62 } else { q.y });
        let l = n.length().max(1e-3);
        let light = smooth(0.52, 0.30, (q - Vec2::new(-0.28, 0.12)).length());
        let rim = k.water * Vec3::new(0.42, 0.72, 0.95);
        (k.water.lerp(rim, smooth(0.55, 1.0, l)).lerp(Vec3::ONE, light), self.lens.cover(1.0 - l, n.x / (l * s), n.y / (l * s)))
    }

    #[inline(always)]
    fn ball(&self, p: Vec2, k: &Colours) -> Dab {
        let (r, gu, gv) = self.slit.at(p.x, p.y);
        let dark = self.lens.cover(1.0 - r, -gu, -gv);
        if dark == 0.0 {
            return if gv > 0.0 && self.heavy > 0.0 { self.fold(p, k) } else { NONE };
        }
        let q = p / self.size;
        // Dark above, and light that has gone through it at the bottom; the pupil in the middle.
        let (eye, size) = (p - self.pupil.0, self.pupil.1);
        let rim = (q.x * q.x + q.y * q.y).sqrt();
        let deep = eye.y / self.size.y;
        let mut glow = smooth(self.glow, self.glow - 1.14, deep) * smooth(0.98, 0.70, rim) * self.warm;
        glow *= 1.0 - 0.85 * smooth(1.18, 0.82, eye.length() / size);
        let mut col = k.ink.lerp(k.amber, glow).lerp(k.honey, glow * glow * smooth(-0.30, -0.85, deep) * 0.75);
        // Looks it far to one side, the white of the eye is seen on the other, within the dark line of the lids.
        let g = 1.0 / (gu * gu + gv * gv).sqrt().max(1e-6);
        let inside = (1.0 - r) * g;
        let white = ((q - self.iris.0).length() - self.iris.1) * self.size.x;
        if white > -0.02 {
            let a = self.lens.cover(white.min(inside - 0.017), 0.7, 0.7) * self.warm;
            col = col.lerp(k.white * lerp(1.0, 0.88, smooth(0.0, 0.8, q.y)), a);
        }
        if self.heavy > 0.0 && gv > 0.0 {
            // The lid lies on the ball, and throws a little shadow on it.
            col = col.lerp(k.ink, 0.8 * self.heavy * smooth(0.035, 0.0, inside) * smooth(0.0, 0.5, gv * g));
        }
        if self.well > 0.0 && gv < 0.0 {
            let a = self.lens.cover((self.well * smooth(0.0, 0.7, -gv * g) - inside).min(inside - 0.010), 0.0, 1.0);
            col = col.lerp(k.water.lerp(Vec3::ONE, 0.45), a * 0.92);
        }
        let (c, s, bright) = self.moon;
        if bright > 0.0 {
            let (a, b) = (p - c, p - c - Vec2::new(-0.36, 0.42) * s);
            let (l, m) = (a.length(), b.length());
            let d = (s - l).min(m - s * 0.98);
            col = col.lerp(k.spark, self.lens.cover(d, 0.7, 0.7) * bright);
        }
        let (c, s) = self.glint;
        if s.x > 1e-3 {
            let d = (p - c) / s;
            let l = d.length().max(1e-3);
            col = col.lerp(Vec3::ONE, self.lens.cover(1.0 - l, d.x / (l * s.x), d.y / (l * s.y)));
        }
        (col, dark)
    }

    /// A lid is as white as the rest, and only its rim is seen. One that is heavy with sleep hangs from a fold as well, as wide
    /// as the eye: sharp where the skin above it ends, soft below, and gone before it comes down to the corners.
    #[inline(never)]
    fn fold(&self, p: Vec2, k: &Colours) -> Dab {
        let s = &self.slit;
        let x = p.x / s.w;
        let end = (x.abs() - 1.0 + s.cap).max(0.0) / s.cap;
        if end >= 1.0 {
            return NONE;
        }
        let [low, high] = s.rims(x);
        let rim = lerp((low + high) * 0.5, high, (1.0 - end * end).sqrt());
        let under = rim + FOLD * (1.0 - x * x) - p.y;
        (k.brow, self.lens.cover(under, 0.0, 1.0) * smooth(0.016, 0.0, under) * smooth(1.0, 0.55, x.abs()) * 0.32 * self.heavy)
    }

    fn sign(&self, p: Vec2, k: &Colours) -> Dab {
        let (q, ball) = (self.there, self.size);
        let stroke = STROKE * ball.x / EYE_W;
        // Hearts and spirals grow; flat ones would look like bats.
        let size = lerp(0.34, 1.0, q);
        let p = p + Vec2::Y * (0.10 * ball.y * (1.0 - q));
        match self.style {
            Style::Squeeze => {
                // The tip points to the beak; the two arms open like scissors.
                let (tip, end) = (Vec2::new(-self.side * ball.x * lerp(1.0, 0.76, q), 0.0), Vec2::new(self.side * ball.x * lerp(1.0, 0.84, q), ball.y * 0.54 * q));
                let (a, b) = (segment(p, tip, end), segment(p, tip, Vec2::new(end.x, -end.y)));
                let (d, n, h) = if a.0 < b.0 { a } else { b };
                (k.ink, self.lens.cover(stroke * lerp(1.12, 0.84, h) - d, n.x, n.y))
            }
            Style::Spiral => {
                // A line that winds outwards: with every turn it is one gap farther from the middle.
                const TURNS: f32 = 2.2;
                let gap = ball.x * 0.50 * size;
                let p = Vec2::new(p.x * self.side, p.y);
                let (s, c) = (self.turn).sin_cos();
                let p = Vec2::new(p.x * c + p.y * s, p.y * c - p.x * s);
                let r = p.length();
                let a = p.y.atan2(p.x) / std::f32::consts::TAU;
                let t = a + (r / gap - a).round().min((TURNS - a).floor()).max((-a).ceil());
                let (y, x) = (TURNS * std::f32::consts::TAU).sin_cos();
                let end = (p - Vec2::new(x, y) * gap * TURNS).length();
                let n = p / r.max(1e-4);
                (k.ink, self.lens.cover(stroke * lerp(0.42, 0.70, q) - (r - gap * t).abs().min(end), n.x, n.y))
            }
            _ => {
                let s = ball.x * 1.95 * size;
                let (x, y) = (p.x.abs() / s, p.y / s + 0.52);
                let (d, n) = if x + y > 1.0 {
                    let a = Vec2::new(x - 0.25, y - 0.75);
                    (a.length() - 0.353_55, a.normalize_or_zero())
                } else {
                    let m = 0.5 * (x + y).max(0.0);
                    let (a, b) = (Vec2::new(x, y - 1.0), Vec2::new(x - m, y - m));
                    let a = if a.length_squared() < b.length_squared() { a } else { b };
                    let inside = (x - y).signum();
                    (a.length() * inside, a.normalize_or_zero() * inside)
                };
                let g = (p - Vec2::new(-s * 0.27, s * 0.28)) / Vec2::new(s * 0.115, s * 0.085);
                let l = g.length().max(1e-3);
                let shine = self.lens.cover(1.0 - l, g.x / (l * s * 0.115), g.y / (l * s * 0.085)) * 0.9;
                let c = k.heart.lerp(k.heart * 0.72, smooth(0.1, -0.5, p.y / s)).lerp(Vec3::ONE, shine);
                (c, self.lens.cover(-d * s, n.x, n.y))
            }
        }
    }

    /// A small stroke of the brush, a little arched: full at the end by the beak, fine at the other one.
    #[inline(never)]
    fn stroke(&self, p: Vec2, k: &Colours) -> Dab {
        let (from, to, [thick, arch], much) = self.brow;
        let arm = to - from;
        let h = ((p - from).dot(arm) / arm.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let d = p - from - arm * h - Vec2::Y * (arch * 4.0 * h * (1.0 - h));
        let n = d.length().max(1e-6);
        (k.brow, self.lens.cover(thick * lerp(1.0, 0.40, h) - n, d.x / n, d.y / n) * much)
    }
}

/// Close over the eyes, only when it means it: they grow out of nothing, and each follows the lid of its own eye. Where
/// fingers crumple the skin there is none. From its end by the beak to the other one, how thick, how strong.
fn brow(f: &Face, i: usize, look: Vec2, lens: &Lens) -> (Vec2, Vec2, [f32; 2], f32) {
    if f.brow <= 0.01 {
        return Default::default();
    }
    let side = if i == 0 { 1.0 } else { -1.0 };
    let e = &f.eye[i];
    let k = lerp(0.55, 1.0, smooth(0.0, 0.7, f.brow));
    // Cross brows come down between the eyes; the one on the side of a crooked smile goes up.
    let cross = (-f.worry).clamp(0.0, 1.0);
    let top = if e.style == Style::Plain { e.upper.clamp(0.3, 1.25) } else { 0.7 } * e.size + 0.45 * (e.size - 1.0);
    let up = lerp(1.0, top, 0.8) + 0.44 + 0.16 * f.wry * side - 0.28 * cross;
    let mid = Vec2::new(-side * (0.006 + 0.022 * cross), EYE_H * up) + look * Vec2::new(0.015, 0.010);
    let arm = Vec2::from_angle(-side * f.worry * 0.50) * (side * 0.040 * k);
    let whole = lens.bent.map_or(1.0, |b| smooth(0.050, 0.025, b[3].iter().fold(0.0, |m, d| d.length().max(m))));
    (mid - arm, mid + arm, [0.018 * k, 0.016 * k * (1.0 - 1.2 * cross)], smooth(0.0, 0.45, f.brow) * whole)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mien;

    const STEP: f32 = 0.006;
    const N: usize = 68;

    /// Where the open eye covers its patch, as rows of a grid.
    fn cover(f: &Face, i: usize) -> Vec<bool> {
        let r = Ready::new(f, i, Lens::flat(100.0));
        let at = |k: usize| (k as f32 - N as f32 * 0.5) * STEP;
        (0..N * N).map(|k| {
            let p = Vec2::new(at(k % N), at(k / N));
            r.slit.at(p.x, p.y).0 < 1.0
        }).collect()
    }
    /// How many separate pieces it has, how large it is, and how much of that is thinner than a line of one pixel or sticks
    /// out in points (at the usual size): what a round brush cannot reach.
    fn measure(on: &[bool]) -> (usize, usize, usize) {
        let near: Vec<(isize, isize)> = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))).collect();
        let get = |m: &[bool], x: isize, y: isize| x >= 0 && y >= 0 && x < N as isize && y < N as isize && m[y as usize * N + x as usize];
        let all = |m: &[bool], any: bool| -> Vec<bool> {
            (0..N * N).map(|k| {
                let (x, y) = ((k % N) as isize, (k / N) as isize);
                let mut c = near.iter().map(|(a, b)| get(m, x + a, y + b));
                if any { c.any(|v| v) } else { c.all(|v| v) }
            }).collect()
        };
        let brushed = all(&all(on, false), true);
        let (size, lost) = (on.iter().filter(|v| **v).count(), on.iter().zip(&brushed).filter(|(a, b)| **a && !**b).count());
        let (mut seen, mut pieces) = (on.iter().map(|v| !v).collect::<Vec<_>>(), 0);
        while let Some(k) = seen.iter().position(|v| !v) {
            pieces += 1;
            let mut todo = vec![k];
            seen[k] = true;
            while let Some(k) = todo.pop() {
                for (a, b) in &near {
                    let (x, y) = ((k % N) as isize + a, (k / N) as isize + b);
                    if get(on, x, y) && !seen[y as usize * N + x as usize] {
                        seen[y as usize * N + x as usize] = true;
                        todo.push(y as usize * N + x as usize);
                    }
                }
            }
        }
        (pieces, size, lost)
    }

    /// Half shut eyes that look straight at you say that they have seen enough of you. These are about to fall asleep: no light
    /// is in them, both lids hang down to the outer corner, and one hardly lower than the other.
    #[test]
    fn sleepy_is_not_disdain() {
        for k in [0.45, 0.6, 0.7] {
            let f = mien::drowsy(k).face;
            let [a, b] = [0, 1].map(|i| Ready::new(&f, i, Lens::flat(100.0)));
            for (r, out) in [(&a, 1.0), (&b, -1.0)] {
                assert!(r.glint.1.max_element() < 0.006, "{k}: there is light in it, {}", r.glint.1);
                let [inner, outer] = [-0.7, 0.7].map(|q| r.slit.rims(q * out)[1]);
                assert!(inner - outer > 0.02, "{k}: the lid is flat, {inner} and {outer}");
                assert!(r.heavy > 0.5, "{k}: no fold is seen over it");
            }
            assert!((a.slit.h - b.slit.h).abs() < 0.10 * EYE_H, "{k}: one is much further open than the other");
        }
    }

    /// Acts glide from any face to any other one, and may stop anywhere: on the way every eye stays one whole eye, without
    /// splinters, holes or thorns.
    #[test]
    fn every_mixture_is_a_clean_eye() {
        let lids = |upper, lower, tilt| Eye { upper, lower, tilt, ..Eye::OPEN };
        let mut eyes = vec![Eye::OPEN, Eye::HAPPY, Eye::ASLEEP, Eye::SLEEPY, Eye::SAD, lids(0.62, 1.0, -0.42), lids(0.15, 0.55, 0.42),
            lids(0.46, 0.95, -0.22), lids(0.45, 0.45, 0.0), lids(-0.3, 1.0, 0.42), lids(1.0, -0.3, -0.42), lids(1.25, 1.2, 0.0)];
        eyes.extend(mien::ALL.iter().map(|m| m.1.face.eye[0]).filter(|e| e.style == Style::Plain));
        for (n, a) in eyes.iter().enumerate() {
            for b in &eyes[n + 1..] {
                for t in 0..=6 {
                    let e = a.mix(*b, t as f32 / 6.0);
                    let look = [[0.0, 0.0], [1.0, 0.3], [-0.6, -1.0]][(n + t) % 3];
                    let (pieces, size, lost) = measure(&cover(&Face { look, heavy: (n % 2) as f32, ..Face::both(e) }, t % 2));
                    assert_eq!(pieces, 1, "{e:?}");
                    // The stroke of a shut eye may end in fine tips. An open one has round corners.
                    let most = if e.open() > 0.35 { 3 } else { 7 };
                    assert!(size > 100 && lost * 100 < size * most, "{lost} of {size} in points: {e:?}");
                }
            }
        }
    }

    /// An eye shuts before it turns into a sign, and the sign opens from there.
    #[test]
    fn no_eye_turns_into_a_sign_before_our_eyes() {
        for (a, b) in [(Eye::OPEN, Eye::HEART), (Eye::HAPPY, Eye::SQUEEZE), (Eye::DIZZY, Eye::SAD), (Eye::HEART, Eye::DIZZY)] {
            let (x, y) = (a.mix(b, 0.499), a.mix(b, 0.501));
            assert_eq!((x.style, y.style), (a.style, b.style));
            assert!(x.open() < 0.02 && y.open() < 0.02, "{x:?} {y:?}");
            assert_eq!((a.mix(b, 0.0), a.mix(b, 1.0)), (a, b));
        }
    }

    /// However the skin is pulled, the eye is never drawn longer nor pressed flatter than it may be.
    #[test]
    fn a_pulled_eye_stays_an_eye() {
        for k in 0..400 {
            let f = |i: u32| ((k * 7 + 3) as f32 * (0.37 + i as f32 * 0.61)).sin();
            // Drawn out along one direction, pressed along another, turned.
            let (a, b, long, short) = (f(0) * 3.0, f(1) * 3.0, 1.0 + 1.2 * f(2).abs(), 1.0 - 0.7 * f(3).abs());
            let skin = |q: Vec2| Vec2::from_angle(b).rotate(Vec2::from_angle(a).rotate(q) * Vec2::new(long, short));
            let lens = Lens::fit(|q| skin(q).extend(0.0), 100.0);
            let [x, y, z] = lens.own;
            let k = 1.0 / (x * z - y * y);
            for i in 0..12 {
                // From a spot of the eye back to the patch, and on to where the skin is now.
                let d = Vec2::from_angle(i as f32 * 0.52);
                let l = skin(Vec2::new(z * d.x - y * d.y, x * d.y - y * d.x) * k).length();
                assert!((LEAST - 0.01..MOST + 0.01).contains(&l), "{l} of {long} {short}");
            }
        }
    }

    /// The eye of a duck that is no larger than a chick is large, for it does not shrink as much as the duck. But it is a
    /// whole one: farther away than `REACH` nobody paints, and it would end there in a straight edge.
    #[test]
    fn a_small_duck_has_whole_eyes() {
        const FINE: usize = 160;
        let k = crate::look::colours();
        for ((name, m), (size, unit)) in mien::ALL.iter().flat_map(|m| (3..=11).flat_map(|i| [74.0, 100.0, 134.0].map(|u| (i as f32 * 0.1, u))).map(move |s| (m, s))) {
            let seen = |size: f32| Sight::new(&m.face, [Lens::fit(|q| (q * size).extend(0.0), unit); 2]);
            // How much of the box around it the paint of an eye fills, and how wide it is on the patch. At the edge of that
            // there is less than half of it, in the last soft pixel.
            let fills = |s: &Sight, i: usize| {
                let (mut n, mut low, mut high) = (0.0, [FINE; 2], [0; 2]);
                for (x, y) in (0..FINE).flat_map(|x| (0..FINE).map(move |y| (x, y))) {
                    let [u, v] = [(x, REACH[0]), (y, REACH[1])].map(|(x, r)| ((x as f32 + 0.5) / FINE as f32 * 2.0 - 1.0) * r);
                    let much = s.at(i, u, v, &k).1;
                    assert!(much < 0.5 || x % (FINE - 1) > 0 && y % (FINE - 1) > 0, "{name}, {size} as large, {unit} pixels a unit: cut off at {u} {v}");
                    if much > 0.5 && v < 0.6 * REACH[1] {
                        n += 1.0;
                        (low, high) = ([low[0].min(x), low[1].min(y)], [high[0].max(x + 1), high[1].max(y + 1)]);
                    }
                }
                let [w, h] = [0, 1].map(|j| (high[j] - low[j]) as f32);
                (n / (w * h), w)
            };
            let (small, usual) = (seen(size), seen(1.0));
            assert!(usual.eyes.iter().all(|e| e.lens.own == Lens::flat(unit).own), "{name}: on the duck as it is its eyes are other ones");
            for i in 0..2 {
                let ((a, w), (b, was)) = (fills(&small, i), fills(&usual, i));
                // (A brow or a tear beside it is in that box, too.)
                let alone = usual.eyes[i].brow.3 == 0.0 && usual.eyes[i].tear.1 == 0.0;
                assert!(!alone || (a - b).abs() < 0.07, "{name}, {size} as large: {a} of its box, and not {b}");
                assert!(w > 0.98 * was, "{name}, {size} as large: it has shrunk more than the duck, {w} of {was}");
            }
        }
    }

    /// A cheek that is drawn away bends the skin like a spoon. The eye on it stays an oval all the same.
    #[test]
    fn a_bent_skin_does_not_bend_the_eye() {
        let ring = || (0..24).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.0));
        // How far these spots, once around, are from the oval that comes closest.
        let off = |rim: Vec<Vec2>| {
            let sum = |f: &dyn Fn(Vec2) -> f32| rim.iter().zip(ring()).fold(Vec2::ZERO, |s, (p, d)| s + *p * f(d));
            let (o, r, s) = (sum(&|_| 1.0) / 24.0, sum(&|d| d.x) / 12.0, sum(&|d| d.y) / 12.0);
            rim.iter().zip(ring()).map(|(p, d)| (*p - o - r * d.x - s * d.y).length()).fold(0.0, f32::max)
        };
        let mut worst = 0.0f32;
        for k in 0..60 {
            let f = |i: u32| ((k * 7 + 3) as f32 * (0.37 + i as f32 * 0.61)).sin() * 1.6;
            let seen = |q: Vec2| q + Vec2::new(f(0) * q.x * q.x + f(1) * q.x * q.y, f(2) * q.y * q.y + f(3) * q.x * q.y);
            let lens = Lens::fit(|q| seen(q).extend(0.0), 100.0);
            let rim = ring().map(|d| d * Vec2::new(EYE_W, EYE_H));
            worst = worst.max(off(rim.clone().map(seen).collect()));
            // Where on the patch is that spot of the eye?
            let there = rim.map(|p| seen((0..12).fold(p, |q, _| q + p - lens.spot(q.x, q.y))));
            let left = off(there.collect());
            assert!(left < 0.0025, "{left}");
        }
        assert!(worst > 0.012, "{worst}");
    }
}
