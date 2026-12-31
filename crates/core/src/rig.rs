//! The puppet: takes the shapes of look.rs, bends them as pose and springs say, and draws them.
use crate::canvas::{join, Block, Canvas};
use crate::face::{self, Face, Patch, Sight, BROW, EYE, REACH};
use crate::light::{self, Ball};
use crate::look;
use crate::mesh::{Mesh, Texture};
use crate::pose::{Pose, Wing};
use crate::raster::{encode4, hex, room_for, Kept, Raster, Spot, Vert};
use crate::reach::{Arm, Hose, Reach};
use crate::shape::{bends, blur, cling, finger, gradient, occlusions, wrap, wrap_limb, Field};
use crate::soft::{Node, Soft, Touched, NODES, SCALP, TIP};
use crate::util::smooth_inlined as smooth;
use glam::{Affine3A, EulerRot, Mat3, Mat3A, Quat, Vec2, Vec3, Vec3A};
use std::cell::OnceCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;
use wide::f32x4;

/// Which piece of the picture a triangle belongs to. Pieces are smooth in themselves; between pieces is an edge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Part { Skin = 0, BeakTop, BeakLow, WingL, WingR, FootL, FootR, Tuft }
const PARTS: usize = 8;
/// What fingers can draw across the body.
const LIMBS: [Part; 4] = [Part::WingL, Part::WingR, Part::FootL, Part::FootR];
const SKIN: u8 = Part::Skin as u8;
const TUFT: u8 = Part::Tuft as u8;
/// The outline around all of them.
const LINE: u8 = PARTS as u8;
/// Pieces from here on are props.
const PROPS: u8 = 16;
/// What may be painted on a triangle of the skin, one bit each (see `Rig::zones`): both eyes, both brows (right of the
/// picture first), the blush; an eye or a brow that goes beyond its place, again right and left. And that the skin itself
/// bends sharply.
const EYES: u8 = 1 | 2;
const BROWS: u8 = 4 | 8;
const BLUSH: u8 = 16;
const ROUND: [u8; 2] = [32, 64];
const SHARP: u8 = 128;
/// Beyond which of its four corners a spot of an eye's place is: they are empty, for an eye is round. One bit each.
fn nook((u, v): (f32, f32)) -> u32 {
    let (u, v) = (u / EYE[1], v / EYE[3]);
    [u + v, u - v, v - u, -u - v].iter().enumerate().fold(0, |b, (i, d)| b | ((*d >= 1.42) as u32) << i)
}

/// On which sides of a box (left, right, lowest, highest) a spot lies, one bit each. If all corners of a triangle lie on the
/// same side of it, the triangle does not touch it.
fn beside((u, v): (f32, f32), [left, right, low, high]: [f32; 4]) -> u32 {
    (u <= left) as u32 | (u >= right) as u32 * 2 | (v <= low) as u32 * 4 | (v >= high) as u32 * 8
}

/// May a triangle touch a box?
fn meets(t: [(f32, f32); 3], place: [f32; 4]) -> bool {
    t.iter().fold(0xF, |same, p| same & beside(*p, place)) == 0
}

/// What the fingers have hold of. Left and right as we see them: L is on the right side of the picture (+x),
/// like index 0 of all pairs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region { Head, CheekL, CheekR, Belly, Back, Butt, WingL, WingR, Beak, FootL, FootR, Tuft }

/// A dot on its skin: between which three corners of that, and how close to each. It goes where the skin goes, however that is
/// squashed, stretched or turned. (`Rig::dot` finds it, `Rig::stands` says where it is.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    of: [u32; 3],
    by: Vec3,
}
/// So much further than the nearest corner of a triangle the one can begin on which the nearest dot is (`Rig::near`).
const BESIDE: f32 = 0.06;
/// The triangles of one of its pieces around a place (`Rig::around`).
pub struct Around {
    part: Part,
    mid: Vec3,
    wide: f32,
    /// Their corners among those of the piece, and the triangles, by the places of their corners in that list.
    corners: Vec<u32>,
    idx: Vec<[u32; 3]>,
}

/// Looks at the stage from a little above, through a long lens.
#[derive(Clone, Copy, Debug)]
pub struct Cam {
    /// Canvas pixels: where the spot under the duck's feet is.
    pub x: f32,
    pub y: f32,
    /// Pixels per duck unit.
    pub unit: f32,
    /// So much nearer to us is everything it sees than it looks: a scene that stands behind the duck keeps its size, and
    /// is still hidden by it.
    pub near: f32,
    /// So many pixels to the right of the duck and below it is what it looks at: that has been left behind (see `beside`).
    left: Vec2,
    /// How far it looks down, in radians. 0.1 is the usual; 0.45 looks onto a bed.
    tilt: f32,
    sin: f32,
    cos: f32,
}

pub const TILT: f32 = 0.10;
pub(crate) const FAR: f32 = 11.0;

impl Cam {
    pub fn new(x: f32, y: f32, unit: f32, tilt: f32) -> Self {
        let (sin, cos) = tilt.sin_cos();
        Cam { x, y, unit, near: 0.0, left: Vec2::ZERO, tilt, sin, cos }
    }
    /// The same camera, but right before something that stands so far to the right of the duck. What is nearer to us is seen larger,
    /// and that much further from the middle of the view. So what stays on the desktop while the duck goes away and comes back has
    /// a middle of its own: before that of the duck it would slide along, and jump as soon as the duck is somewhere else.
    pub fn before(&self, x: f32) -> Self {
        Cam { x: self.x + x * self.unit, ..*self }
    }
    /// The same, before what has been left behind, so many pixels to the right of the duck and below it.
    pub fn beside(&self, by: Vec2) -> Self {
        Cam { x: self.x + by.x, y: self.y + by.y, left: self.left + by, ..*self }
    }
    /// For what it wears: that goes along with it even when the rest has been left behind. (The head goes up into its hat, else.)
    pub fn worn(&self) -> Self {
        self.beside(-self.left)
    }
    pub(crate) fn tilt(&self) -> f32 {
        self.tilt
    }
    /// Away from us, on the stage.
    pub fn ahead(&self) -> Vec3 { Vec3::new(0.0, -self.sin, -self.cos) }
    /// From the stage (duck units, y up, z towards us) to pixels right, pixels down, nearness.
    #[inline(always)]
    pub fn see(&self, p: Vec3) -> [f32; 4] {
        let (y, z) = (p.y * self.cos - p.z * self.sin, p.y * self.sin + p.z * self.cos);
        self.project(f32x4::from([p.x, y, z, 0.0]))
    }
    /// The same for a spot in the camera's own axes.
    #[inline(always)]
    fn project(&self, p: f32x4) -> [f32; 4] {
        let s = self.unit * FAR / (FAR - p.to_array()[2]);
        (p * f32x4::from([s, -s, 1.0, 0.0]) + f32x4::from([self.x, self.y, self.near, 0.0])).to_array()
    }
    pub fn at(&self, p: Vec3) -> Vec2 {
        let q = self.see(p);
        Vec2::new(q[0], q[1])
    }
    /// The place on the stage that is seen at a pixel, so near (see `see`).
    pub fn place(&self, px: Vec2, near: f32) -> Vec3 {
        let near = near - self.near;
        let s = self.unit * FAR / (FAR - near);
        let (x, y) = ((px.x - self.x) / s, (self.y - px.y) / s);
        Vec3::new(x, y * self.cos + near * self.sin, near * self.cos - y * self.sin)
    }
    /// The spot of the plane z = 0 of the stage that is seen at a pixel.
    pub fn stage(&self, px: Vec2) -> Vec2 {
        Vec2::new((px.x - self.x) / self.unit, (self.y - px.y) / self.unit)
    }
}

/// How a prop is painted: its corners' colours under the studio light, or a picture.
#[derive(Clone)]
pub struct Paint {
    /// 0 soft like cloth and plumage, 1 satin like wood and beaks, 2 glossy like glass. (3: see `HOLE`.)
    pub gloss: u8,
    /// Mixed into the light, for a glow of its own. 0: only lit from outside.
    pub glow: f32,
    /// A picture laid over it by Mesh::uv, times the corners' colours.
    pub skin: Option<Rc<Texture>>,
    /// The picture already holds the light that falls on it (baked in Blender): the studio light is left out.
    pub baked: bool,
    /// Its triangles are so narrow, or so even, that light is asked for at their corners only (see `Raster::draw`).
    pub gentle: bool,
}

impl Paint {
    pub const SOFT: Paint = Paint { gloss: 0, glow: 0.0, skin: None, baked: false, gentle: false };
    pub const GENTLE: Paint = Paint { gloss: 0, glow: 0.0, skin: None, baked: false, gentle: true };
    pub const SATIN: Paint = Paint { gloss: 1, glow: 0.0, skin: None, baked: false, gentle: false };
    pub const GLOSSY: Paint = Paint { gloss: 2, glow: 0.0, skin: None, baked: false, gentle: false };
    /// The picture below shows it already: it only hides what is behind it, and what is seen there is that picture.
    pub const HOLE: Paint = Paint { gloss: 3, glow: 0.0, skin: None, baked: false, gentle: false };
    pub fn picture(t: Rc<Texture>, baked: bool) -> Paint {
        Paint { gloss: 0, glow: 0.0, skin: Some(t), baked, gentle: false }
    }
}

/// What is painted at a spot.
struct Look<'a> {
    col: f32x4,
    /// Paint that lies on top like a sticker, and how much it covers: eyes, brows, the inside of the beak. No lamp makes
    /// it pale, wherever the head turns.
    dab: face::Dab,
    ball: &'a Ball,
    glow: f32,
    /// The light is in the colour already.
    baked: bool,
}

struct Bound {
    part: Part,
    mesh: Mesh,
    /// How much a corner goes with the head (1) and not with the body (0). On a wing: how close it is to the shoulder. On a foot:
    /// see `footward`.
    head: Vec<f32>,
    /// For each soft part the corners that go with it, and how much. Most go with none.
    pulls: [Vec<(u32, f32)>; NODES],
    /// Belly that fills with air. On the beak: how much a smile lifts it.
    air: Vec<f32>,
    /// From the direction its triangles give a corner to the one the true shape has there: takes the ripples out of the
    /// light. And above 0: it faces the viewer at least this much, for folds and roots: seen from the side they would be
    /// dark lines.
    fix: Vec<[f32; 4]>,
    /// The corners that have colour to lose, and what is left of it when the mood is at the bottom.
    dull: Vec<(u32, Vec3)>,
    /// Those of the skin around each shoulder, and how close they are to it.
    arms: [Vec<(u32, f32)>; 2],
    /// Those of a wing that go over into the body when it lies there, and how much.
    grown: Vec<(u32, f32)>,
    /// On the beak: so much nearer than it is each corner is drawn when we see it from the side. (See `rooting`.)
    root: Vec<f32>,
}

/// The places on the skin that an eye or a cheek may slide to while the head turns: along a line around the middle of the
/// head, from nearer to the beak to nearer to the back of the head.
struct Slide([Patch; SLIDES]);
const SLIDES: usize = 14;
/// Where the first of them is, and the last: angles around the middle of the head, 0 is where it is at rest.
const SLIDE: [f32; 2] = [-0.30, 0.48];

impl Slide {
    /// `at`: on the face (x, y).
    fn on([x, y]: [f32; 2]) -> Self {
        // Straight at the face first; then round the middle of the head at the same height.
        let mut z = 1.6;
        while look::skin(Vec3::new(x, y, z)) > 0.0005 && z > -1.0 {
            z -= look::skin(Vec3::new(x, y, z)).max(0.0004);
        }
        let from = x.atan2(z);
        Slide(std::array::from_fn(|i| {
            let (s, c) = (from + x.signum() * (SLIDE[0] + (SLIDE[1] - SLIDE[0]) * i as f32 / (SLIDES - 1) as f32)).sin_cos();
            let out = Vec3::new(s, 0.0, c);
            let mut r = x.hypot(z);
            for _ in 0..12 {
                r -= look::skin(Vec3::Y * y + out * r) * 0.95;
            }
            let c = Vec3::Y * y + out * r;
            Patch::on(c, gradient(&look::skin, c))
        }))
    }
    /// `by`: how far it has slid (radians, + away from the beak).
    fn at(&self, by: f32) -> Patch {
        let x = ((by - SLIDE[0]) / (SLIDE[1] - SLIDE[0])).clamp(0.0, 1.0) * (SLIDES - 1) as f32;
        let i = (x as usize).min(SLIDES - 2);
        let (a, b, t) = (&self.0[i], &self.0[i + 1], x - i as f32);
        Patch { c: a.c.lerp(b.c, t), t: a.t.lerp(b.t, t).normalize(), b: a.b.lerp(b.b, t).normalize() }
    }
}

/// A hollow that a fingertip presses into the skin, as the light finds it: its middle on the duck at rest, the way from there
/// along the skin towards the window, and how strong light and shade are (see `light::hollow`).
#[derive(Clone, Copy, PartialEq)]
struct Pit {
    at: Vec3,
    lit: Vec3,
    much: f32,
}

pub struct Rig {
    parts: Vec<Bound>,
    /// Where eyes and cheeks may be, and where they are now.
    slides: [[Slide; 2]; 2],
    eyes: [Patch; 2],
    /// Eyes and brows as they are seen just now.
    sight: Sight,
    cheeks: [Patch; 2],
    balls: [Ball; 3],
    /// The studio's light on its own plumage.
    plume: Ball,
    colours: look::Colours,
    verts: Vec<Vert>,
    idx: Vec<u32>,
    mats: Vec<u8>,
    paints: Vec<Paint>,
    duck: (usize, usize),
    frame: Frame,
    /// What may be painted on each triangle of the skin, one bit each.
    zones: Vec<u8>,
    /// The triangles where light and colour change so slowly now that their corners tell enough; those of the other pieces
    /// of the duck are always the same.
    gentle: Vec<bool>,
    calm: Vec<bool>,
    /// Every side of the duck's triangles (see `sides`), and which triangles face us now.
    sides: Vec<[u16; 4]>,
    /// From here on they are those of the skin and the curl that hide under something.
    under: usize,
    /// Those of them where a piece turns away from us.
    edge: Vec<[u16; 4]>,
    /// The triangles of the skin around the tail.
    rump: Vec<u16>,
    /// Where the curl ends inside of the head: two corners, and the only triangle there. And where the beak goes into the
    /// cheek (see `rooting`).
    open: Vec<[u16; 3]>,
    brink: Vec<[u16; 3]>,
    front: Vec<bool>,
    /// For each corner of the outline the two of the duck that it goes with; and for each of those where the outline begins
    /// among the corners of the picture (0: it has none now).
    lined: Vec<[u16; 2]>,
    posts: Vec<u32>,
    /// The sides that have an outline now, and of which piece they are; and for every corner the one that stands for it.
    rim: Vec<[u16; 3]>,
    roots: Vec<u16>,
    /// How many sides of the outline meet at a corner; and FAINT.
    ends: Vec<u8>,
    /// Which way is out, there: right and up, as far as these sides are long; and how long they would be at rest.
    away: Vec<Vec3>,
    /// How far the skin reaches in each row of pixels, and in each column. And: does something pull at it?
    spread: [Vec<[f32; 2]>; 2],
    /// Sides that may lie on the piece itself, and a spot just outside of each.
    inner: Vec<(u32, [f32; 2])>,
    /// The outline of a piece: from where to where (down, right).
    lines: Vec<[[f32; 2]; 2]>,
    pulled: bool,
    /// For each corner: it lies close to another part (1), so moving to and fro shows where they meet. (0: it does not.)
    close: Vec<f32>,
    /// The triangles that eyes, brows and blush may slide over, on the right of the picture and on the left.
    facial: [Facial; 2],
    /// For their corners: on which sides of the places of eye, brow and blush they lie (see `land`); and on which sides of
    /// eye and brow as they are now.
    beside: Vec<u32>,
    beyond: Vec<u32>,
    /// How far around the head we are, for each eye (see `face`); and how far the curl has turned to us.
    near: [f32; 2],
    pub(crate) curl: f32,
    /// How much each wing lies on the body before us (see `Frame::beside`), or just hangs down, or is lifted off its side, or
    /// feels about behind its back; and the body there.
    lies: [f32; 2],
    hangs: [f32; 2],
    lifts: [f32; 2],
    backs: [f32; 2],
    /// How much the chin hangs over the chest, see `Frame::tucked`.
    tucked: f32,
    /// How much nearer to us wings and feet are drawn because fingers pull them across the body, see `across`.
    over: [f32; 4],
    /// How much the flesh draws back behind each wing that moves before it: that of the trunk, and that of the head (see
    /// `retreat`).
    moves: [[f32; 2]; 2],
    /// Which corners of the beak lie on the cheek and on the chin, and how much; and how much each of them belongs to the red top
    /// of the lower half (see `pout`). Then the corners of the cut at its root under the chin, and some before that.
    lips: Vec<(u32, f32, f32)>,
    chin: [Vec<u32>; 2],
    /// How much all of `lips` come nearer in this picture. For that: how far above its beak our eyes are, as its head sees it,
    /// and which way is down for it in the picture.
    pout: f32,
    above: f32,
    down: Vec2,
    /// Which corners are drawn at another depth than they are at, and at which: in order.
    depths: Vec<(u32, f32)>,
    trunk: Oval,
    /// The corners of the skin around each shoulder; and for which `lies` the roots of the wings have their colours now.
    flanks: [Vec<u16>; 2],
    worn: [f32; 2],
    /// Those that a wing throws its shade on when it lies there, and how much, for some ways to look at it (see `shades`);
    /// and which way that is now, and how strong it is.
    casts: [Vec<(u16, [f32; WAYS])>; 2],
    cast: [[f32; 2]; 2],
    /// Where fingertips are pressed in now, and where that still swings.
    pits: Vec<Pit>,
    /// The corners of the skin on top of its head, around the curl; those of its throat and of the chest under it.
    crown: Vec<u16>,
    throat: Vec<u16>,
    /// To the right for us, as the head sees it.
    right: Vec3,
    /// How each prop is painted, and its first corner: for noticing that it has changed.
    stamps: Vec<(u64, usize)>,
    last: Shown,
    /// How far each corner has moved since the last picture, in pixels.
    moved: Vec<f32>,
    /// The longest way that any of them went. None: other things are there than before.
    pub stride: Option<f32>,
    /// The same for what is painted on it: lids, gaze, a blush.
    pub twitch: f32,
    /// 1 is day; less is a darker, warmer room.
    pub daylight: f32,
    /// How much colour has gone out of its blush, and a little out of the tips of curl and wings, 0 to 1. Beak and feet stay
    /// as they are: else it would be another duck.
    pub pale: f32,
    /// How pale the corners are now.
    faded: f32,
    /// What its wings reach for, on top of the pose. Like the hooks: the one on the right of the picture first.
    pub reach: [Reach; 2],
    arms: [Arm; 2],
    hooks: [Fastener; HOOKS],
    small: Vec<Small>,
    /// The rows of pixels of the last picture that have a rim (see `rim`).
    rims: Vec<std::ops::Range<usize>>,
    /// Around which click it held others besides.
    pub(crate) click: Option<(Vec2, f32)>,
    /// Another light than the studio's, for this picture only (see `relight`); and how often it has fallen on some corner
    /// in another way than the time before.
    lamp: Option<Rc<[Ball; 3]>>,
    shades: u32,
    /// The only triangles of the duck that are drawn in this picture (see `veil`).
    seen: Option<Rc<[u32]>>,
    /// And if those are the ones above some height, that height (see `above`).
    level: Option<f32>,
    /// The border they are cut off at, and before which camera (see `only`).
    border: Option<(Cam, Far)>,
    /// The corners of the duck around which nothing is left out of this picture: found as soon as somebody asks (see `shows`).
    whole: OnceCell<Vec<bool>>,
}

/// How far a place of the stage is on the side of a border that is seen (duck units; below 0: it is not).
pub type Far = Box<dyn Fn(Vec3) -> f32>;

/// The foot of the tuft's stalk, above the hem that lies on the skin.
const WILT: Vec3 = look::CURL[3].0;

/// Something that is hard to hit: some of its corners, and how wide a rim around it is still the same thing for a click, in
/// pixels at 100%.
struct Small(Vec<u32>, f32);

/// The part of the skin where an eye, its brow and the blush under it may be.
#[derive(Default)]
struct Facial {
    triangles: Vec<u32>,
    corners: Vec<u32>,
    /// Where each of the corners is, seen from the middle of the eye.
    spots: Vec<(f32, f32)>,
}

impl Facial {
    /// `m`: 1 on the right of the picture, -1 on the left.
    fn on(skin: &Mesh, m: f32) -> Self {
        let may = |p: Vec3| p.x * m > -0.02 && p.y > look::CHEEK[1] - 0.2 && p.y < look::EYE[1] + 0.36 && p.z > ASIDE;
        let triangles: Vec<u32> = (0u32..).zip(skin.idx.chunks_exact(3)).filter(|(_, t)| t.iter().any(|i| may(skin.pos[*i as usize]))).map(|t| t.0).collect();
        let mut corners: Vec<u32> = triangles.iter().flat_map(|t| &skin.idx[*t as usize * 3..][..3]).copied().collect();
        corners.sort_unstable();
        corners.dedup();
        Facial { spots: vec![(0.0, 0.0); corners.len()], triangles, corners }
    }
}

/// Further back than this no eye ever slides.
const ASIDE: f32 = -0.30;
/// Further back than this is the tail, and what belongs to it.
const BEHIND: f32 = -0.30;

/// What a picture showed: enough to tell how far a later one is from it.
#[derive(Default)]
pub struct Shown {
    near: [f32; 2],
    cast: [[f32; 2]; 2],
    over: [f32; 2],
    pits: Vec<Pit>,
    /// Where the corners were, one in so many. None: nothing is known, all has to be drawn.
    spots: Vec<[f32; 4]>,
    triangles: usize,
    stamps: Vec<(u64, usize)>,
    shades: u32,
    duck: bool,
    sight: Sight,
    face: Face,
    flush: f32,
    pale: f32,
    beak: f32,
    daylight: f32,
    lamp: Option<Rc<[Ball; 3]>>,
    seen: Option<Rc<[u32]>>,
}

impl Shown {
    pub fn bytes(&self) -> usize {
        self.spots.capacity() * 16 + self.stamps.capacity() * 16 + self.pits.capacity() * size_of::<Pit>()
    }
}

/// Into how many steps the bend of the neck is cut, and that of a leg.
const BENDS: usize = 25;
const SLICES: usize = 12;

/// The duck's joints for this moment.
#[derive(Clone, Copy)]
struct Frame {
    /// Duck (after bending) to stage.
    root: Affine3A,
    body: Affine3A,
    head: Affine3A,
    /// What the feet hang on: nothing while they stand.
    feet: Affine3A,
    squash: Vec3,
    /// Where the neck sits on the trunk, how the head is turned on it, and how far it was moved off it.
    neck: Affine3A,
    turn: Quat,
    crane: Vec3,
    /// How trunk and head are drawn out of shape.
    drawn: [Mat3A; 2],
    /// Where we are, as the body sees it.
    us: Vec3,
}

impl Default for Frame {
    fn default() -> Self {
        let i = Affine3A::IDENTITY;
        Frame { root: i, neck: i, body: i, head: i, feet: i, squash: Vec3::ONE, turn: Quat::IDENTITY, crane: Vec3::ZERO, drawn: [Mat3A::IDENTITY; 2], us: Vec3::Z }
    }
}

/// How a foot is moved, and its leg.
struct Step {
    /// How far the foot is moved from where it stands at rest, and how it is turned in its ankle; the same for the root of its leg.
    bones: [(Vec3, Quat); 2],
    /// How much that leg goes up behind the belly; how much the foot is before it, and the leg goes straight away from us.
    behind: f32,
    before: f32,
}

/// So much further to the front a foot is than it is lifted.
pub const STEP: f32 = 3.6;

/// Seen from the side one foot stands before the other: so far ahead this one is then (duck units, along the body), and so
/// much more it points outwards, for we want to see the toes of the one on our side. `m`: 1 on the right of the picture, -1
/// on the left.
pub fn astride(yaw: f32, m: f32) -> [f32; 2] {
    let ours = -yaw.sin() * m;
    let k = smooth(0.55, 0.95, ours.abs());
    if ours > 0.0 { [-0.055 * k, 0.35 * k] } else { [0.055 * k, 0.0] }
}

/// Does a foot stand or hang (1), or does it show us its sole, for the duck sits (0)?
pub fn upright(pitch: f32) -> f32 {
    smooth(1.15, 0.80, pitch)
}

/// The other end of a leg, at rest (see `look::foot`).
const HOCK: Vec3 = Vec3::new(look::ANKLE.x - 0.010, 0.18, -0.03);
/// The tips of its toes.
const TIPS: [Vec3; 3] = [Vec3::new(0.13, 0.04, 0.30), Vec3::new(0.33, 0.04, 0.34), Vec3::new(0.49, 0.04, 0.21)];

/// So much nearer to us than it is a leg is drawn that goes straight away from us (see `Rig::bend`).
const SHORT: f32 = 0.30;

/// Where a foot turns, at rest. `m`: 1 on the right of the picture, -1 on the left.
fn ankle(m: f32) -> Vec3 {
    look::ANKLE * Vec3::new(m, 1.0, 1.0)
}

impl Frame {
    /// `soft`: its springs draw trunk and head out of shape, too.
    fn of(pose: &Pose, soft: Option<&Soft>) -> Self {
        let s = (pose.squash + soft.map_or(0.0, |s| s.squash)).clamp(0.35, 1.8);
        let root = Affine3A::from_translation(Vec3::new(pose.at.x, pose.at.y, 0.0))
            * about(Vec3::new(0.0, pose.pivot, 0.0), Quat::from_euler(EulerRot::YXZ, pose.yaw, -pose.pitch, pose.roll))
            * Affine3A::from_scale(Vec3::splat(pose.size));
        let stiff = Affine3A::from_translation(pose.hips) * about(look::HIP, turn(pose.lean));
        let (trunk, skull) = soft.map_or((Affine3A::IDENTITY, Affine3A::IDENTITY), Soft::stretch);
        let body = stiff * trunk;
        let mut f = Frame {
            root,
            body,
            head: body,
            feet: mix(Affine3A::IDENTITY, body, soft.map_or(0.0, Soft::air)),
            squash: Vec3::new(1.0 / s.sqrt(), s, 1.0 / s.sqrt()),
            // The head sits on the trunk, wherever its neck has got to.
            neck: Affine3A { matrix3: stiff.matrix3, translation: body.transform_point3a(look::NECK.into()) },
            turn: turn(pose.head),
            crane: pose.crane,
            drawn: [trunk.matrix3, skull.matrix3],
            us: Vec3::from((root.matrix3 * stiff.matrix3).transpose() * Vec3A::Z).normalize_or(Vec3::Z),
        };
        f.head = f.nape(1.0);
        f
    }
    /// How flesh moves that goes with the head by `h`. In between, the neck bends like rubber, a little more at every
    /// height: a mix of two places would shrink where it twists, and tear where it folds.
    fn nape(&self, h: f32) -> Affine3A {
        let bent = Mat3A::from_quat(Quat::IDENTITY.lerp(self.turn, h)) * (self.drawn[0] * (1.0 - h) + self.drawn[1] * h);
        self.neck * Affine3A { matrix3: bent, translation: (self.crane * h - bent * look::NECK).into() }
    }
    /// How far its chin has sunk onto its chest: then there is a fold between them.
    fn sunk(&self) -> f32 {
        let chin = Vec3A::new(0.0, 0.16, 0.50);
        chin.y - (Mat3A::from_quat(self.turn) * (self.drawn[1] * chin) + Vec3A::from(self.crane)).y
    }
    /// How much its neck is pushed together because it draws in its head: then its chin hangs over the chest from side to side.
    fn tucked(&self) -> f32 {
        smooth(0.10, 0.15, -self.crane.y)
    }
    /// How much a wing lies on the body before us: at rest, and seen from its own side. `m`: 1 on the right of the picture,
    /// -1 on the left.
    fn beside(&self, w: &Wing, m: f32) -> f32 {
        self.facing(m) * (1.0 - smooth(0.0, 0.9, w.raise.abs().max(w.swing.abs())))
    }
    /// How much this side of its body is turned to us.
    fn facing(&self, m: f32) -> f32 {
        smooth(0.15, 0.95, self.us.x * m)
    }
    /// Where a wing points: up along the trunk, and to us. (-1 to 1.) 0: the one on the right of the picture.
    fn points(&self, pose: &Pose, i: usize) -> [f32; 2] {
        let way = look::NODES[Node::WingL as usize + i].0 - look::SHOULDER * Vec3::new([1.0, -1.0][i], 1.0, 1.0);
        let turned = self.limb(pose, [Part::WingL, Part::WingR][i]).map_or(Vec3A::ZERO, |m| (m.matrix3 * Vec3A::from(way)).normalize_or_zero());
        [turned.dot(self.body.matrix3.y_axis), (self.root.matrix3 * turned).normalize_or_zero().z]
    }
    /// How a wing or a foot hangs on its joint.
    fn limb(&self, pose: &Pose, part: Part) -> Option<Affine3A> {
        let m = if matches!(part, Part::WingL | Part::FootL) { 1.0 } else { -1.0 };
        let i = (m < 0.0) as usize;
        Some(match part {
            Part::WingL | Part::WingR => {
                let w = pose.wing[i];
                let o = Vec3::new(look::SHOULDER.x * m, look::SHOULDER.y, look::SHOULDER.z);
                let up = w.raise.clamp(0.0, 1.6);
                // A wing at rest lies along the body: seen from the side its tip points to the tail, and we see its broad
                // side.
                let rest = 1.0 - smooth(0.0, 0.9, w.raise.abs().max(w.swing.abs()));
                let beside = self.beside(&w, m);
                // Raised, it turns its feathers to the front.
                let twist = w.twist - 0.30 * up + TWIST * beside;
                let back = BACK * beside;
                // The one beyond the body stays there: a tip that just peeps out would be a wart on its side.
                let tucked = 0.22 * smooth(0.25, 0.50, -self.us.x * m) * smooth(0.10, 0.30, self.us.z) * rest;
                self.body * about(o, Quat::from_euler(EulerRot::ZXY, (w.raise + 0.35 * smooth(0.5, 1.3, w.raise) - tucked) * m, back - w.swing, twist * m))
            }
            Part::FootL | Part::FootR => self.foot(i, self.step(pose, i).bones[0]),
            _ => return None,
        })
    }
    /// 0: the foot on the right of the picture.
    fn step(&self, pose: &Pose, i: usize) -> Step {
        let (w, m, on) = (pose.foot[i], [1.0, -1.0][i], pose.planted[i]);
        let [ahead, out] = astride(pose.yaw, m);
        // The fat belly is in the way: a foot that is lifted comes out in front of it.
        let high = w.at.y.max(0.0);
        let at = w.at + Vec3::Z * (high * STEP + ahead);
        let turned = Quat::from_euler(EulerRot::YXZ, (w.yaw + out) * m, -w.pitch, 0.0);
        // (One that shows us its sole hides its leg. And what cannot be seen is not done at all: standing there it looks as if it had no bones.)
        let much = smooth(0.0, 0.07, high).max(on) * upright(w.pitch);
        if much < 1e-4 {
            return Step { bones: [(at, turned); 2], behind: 0.0, before: 0.0 };
        }
        let [o, hock] = [ankle(m), HOCK * Vec3::new(m, 1.0, 1.0)];
        let leg = turned * (hock - o);
        let us = (self.root.matrix3 * self.feet.matrix3).inverse() * Vec3A::new(0.0, TILT, 1.0);
        // Where that is when the middle of the belly is 0 and it ends at 1, and the way back from there to where it is no more than
        // `most`. (Not for what is much further away than `reach`.)
        let inside = self.body.inverse() * self.feet;
        let of = |p: Vec3| (inside.transform_point3(p) - look::TRUNK[0]) / look::TRUNK[1];
        let back = |q: Vec3, most: f32, reach: f32| {
            let v = inside.inverse().transform_vector3((q.clamp_length_max(most) - q) * look::TRUNK[1]);
            v * smooth(2.0 * reach, reach, v.length())
        };
        let to_us = (Vec3::from(inside.matrix3 * us) / look::TRUNK[1]).normalize();
        // Whatever side we look from, a foot that is lifted well stays at the belly, and one that is let down leaves it little by little: it
        // must not drop in the last moment. (On this side of it, the further it comes in the nearer to us, or its heel would sink into the
        // round belly.) What stands on something up there is not pulled at all, and its leg is as long as it has to be.
        let pull = (1.0 - on) * (high / 0.15).min(1.0).powi(2) * smooth(1.10, 0.40, w.pitch);
        let q = of(o + at);
        let deep = q.dot(to_us);
        let before = smooth(0.3, 0.7, deep);
        let inward = back(q - to_us * deep, 1.0 - 0.1 * before, 0.35) * (much * pull);
        let nearer = Vec3::from(us.normalize()) * inward.length() * 1.2 * smooth(0.0, 0.3, deep);
        let at = at + inward + nearer;
        // If it is before the belly now, its leg goes straight away from us, and all that is seen of it is the round top of the foot. Else its
        // leg goes into the belly, and is taken along by one that swings back under the tail.
        let q = of(o + at - nearer);
        let before = before * smooth(1.25, 1.0, (q - to_us * q.dot(to_us)).length());
        let want = (leg - nearer + back(of(o + at - nearer + leg), 0.74, 0.15 + 0.35 * (1.0 - pull)) * much).lerp(Vec3::from(us) * -0.30, before * much);
        let bent = turned.slerp(Quat::from_rotation_arc(leg.normalize(), want.normalize()) * turned, before.max(1.0 - pull) * much);
        let behind = smooth(0.0, 0.02, high).max(on) * upright(w.pitch) * (1.0 - before);
        Step { bones: [(at, turned), (at + want - bent * (hock - o), bent)], behind, before: much * before }
    }
    /// How one of the two moves: a foot, or the root of its leg.
    fn foot(&self, i: usize, (at, turned): (Vec3, Quat)) -> Affine3A {
        self.feet * Affine3A::from_translation(at) * about(ankle([1.0, -1.0][i]), turned)
    }
    /// How a slice of a leg moves that goes with the foot by `h`, and else with the root. From one to the other the middle of the leg goes
    /// straight, and every slice is turned a little further than the last: so it is as thick as ever, however sharply it bends.
    fn leg(&self, i: usize, bones: [(Vec3, Quat); 2], h: f32) -> Affine3A {
        let [foot, root] = bones.map(|b| self.foot(i, b));
        if foot == root {
            return foot;
        }
        let m = [1.0, -1.0][i];
        let [o, hock] = [ankle(m), HOCK * Vec3::new(m, 1.0, 1.0)];
        let turned = self.feet.matrix3 * Mat3A::from_quat(bones[1].1.slerp(bones[0].1, h));
        let mid = root.transform_point3(hock).lerp(foot.transform_point3(o), h);
        Affine3A { matrix3: turned, translation: Vec3A::from(mid) - turned * Vec3A::from(hock.lerp(o, h)) }
    }
    /// How flesh moves that goes with the last of the bones of its piece by `h`, and else with the first (see `Bound::head`).
    fn bone(&self, pose: &Pose, part: Part, h: f32) -> Affine3A {
        match part {
            Part::FootL | Part::FootR => {
                let i = (part == Part::FootR) as usize;
                self.leg(i, self.step(pose, i).bones, h)
            }
            _ => self.limb(pose, part).unwrap_or_else(|| self.nape(h)),
        }
    }
    /// Where a spot of the skin at rest is on the stage.
    fn place(&self, rest: Vec3) -> Vec3 {
        self.root.transform_point3(self.nape(headward(rest)).transform_point3(rest) * self.squash)
    }
}

/// How much a spot of the skin goes with the head (1) and not with the body (0).
fn headward(p: Vec3) -> f32 {
    // The tail stands up as high as the neck, but it does not turn with the head.
    smooth(look::NECK_BAND[0], look::NECK_BAND[1], p.y) * (1.0 - 1.5 * tail(p)).max(0.0)
}

/// How much a spot of a foot goes with that (1) and not with the root of its leg (0).
fn footward(p: Vec3) -> f32 {
    smooth(0.236, look::ANKLE.y - 0.010, p.y)
}

/// Both are the same thing, or nothing.
fn one<T: ?Sized>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    a.as_ref().map(Rc::as_ptr) == b.as_ref().map(Rc::as_ptr)
}

fn mirror(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, p.z)
}

/// Between two joints, as flesh between two bones is.
fn mix(a: Affine3A, b: Affine3A, k: f32) -> Affine3A {
    Affine3A { matrix3: a.matrix3 * (1.0 - k) + b.matrix3 * k, translation: a.translation.lerp(b.translation, k) }
}

/// Between two neighbours in a row of bones, at the place `x`.
#[inline(always)]
fn between<const N: usize>(bones: &[[f32x4; N]; BENDS], x: f32) -> [f32x4; N] {
    let i = (x as usize).min(BENDS - 2);
    let (a, b, t) = (&bones[i], &bones[i + 1], f32x4::splat(x - i as f32));
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// Is a spot of a curl still at its root, which is one with the skin (1), or out in the air (0)?
fn rooted(p: Vec3) -> f32 {
    smooth(0.09, 0.03, look::skin(p))
}

/// How much a spot of the skin belongs to the tail: all of it up to its tip, and ever less around.
fn tail(p: Vec3) -> f32 {
    let (c, reach) = look::NODES[Node::Tail as usize];
    let up = look::DRAKE[4].0 - c;
    let c = c + up * ((p - c).dot(up) / up.length_squared()).clamp(0.0, 1.0);
    (-(p - c).length_squared() / (2.0 * reach * reach)).exp()
}

/// Is a spot of a wing at the shoulder (1), where it grows out of the body and has no outline of its own?
fn shoulder(p: Vec3) -> f32 {
    smooth(0.36, 0.10, (Vec3::new(p.x.abs(), p.y, p.z) - look::SHOULDER).length())
}

/// The shade of a wing on the skin it lies on is worked out beforehand for so many ways to look at it, from the front to its
/// side.
const WAYS: usize = 5;

/// How much shade there is at a spot of the skin on the right of the picture: light comes from above, so it lies below.
fn shades(p: Vec3) -> [f32; WAYS] {
    std::array::from_fn(|k| {
        let turned = (aside(k as f32 / (WAYS - 1) as f32)).inverse();
        let q = look::SHOULDER + turned * (p + Vec3::new(0.0, 0.050, 0.035) - look::SHOULDER);
        smooth(0.055, -0.020, look::wing(q))
    })
}

/// That between two of these ways (0 the first, 1 the last), and how strong it is.
fn seen_from(ways: &[f32; WAYS], [way, much]: [f32; 2]) -> f32 {
    let x = way.clamp(0.0, 1.0) * (WAYS - 1) as f32;
    let i = (x as usize).min(WAYS - 2);
    (ways[i] + (ways[i + 1] - ways[i]) * (x - i as f32)) * much
}

/// How a wing at rest is turned that lies on the body so much (see `Frame::beside`), on the right of the picture.
fn aside(beside: f32) -> Quat {
    Quat::from_euler(EulerRot::ZXY, 0.0, BACK * beside, TWIST * beside)
}
const BACK: f32 = 0.45;
const TWIST: f32 = 0.85;

/// So much less of a hollow's shade falls where the blush is at its strongest.
const PALM: f32 = 1.0;
/// How much light a spot of the skin loses in the hollows that fingertips press in: also where the foot of the curl lies on it,
/// but not further up.
fn hollowed(pits: &[Pit], [x, y, z, _]: [f32; 4], part: u8) -> f32 {
    let own = if part == TUFT { smooth(WILT.y + 0.05, WILT.y, y) } else { 1.0 };
    let all = pits.iter().map(|p| {
        let from = (Vec3::new(x, y, z) - p.at) * (1.0 / TIP);
        let far = from.length_squared();
        if far < 1.0 { light::hollow(far, from.dot(p.lit), p.much) } else { 0.0 }
    });
    own * all.sum::<f32>()
}

/// Is a spot of the skin where chin and chest meet when the head sinks?
fn throat(p: Vec3) -> f32 {
    smooth(0.58, 0.70, p.y) * smooth(1.12, 1.00, p.y)
}

/// Light that bounces between coloured walls: dark corners take on the colour, not grey.
pub fn shaded(albedo: Vec3, open: f32) -> Vec3 {
    let a = albedo * 2.0404 - Vec3::splat(0.3324);
    let b = albedo * -4.7951 + Vec3::splat(0.6417);
    let c = albedo * 2.7552 + Vec3::splat(0.6903);
    let v = ((a * open + b) * open + c) * open;
    albedo * v.max(Vec3::splat(open))
}

/// e to the power of -x, for x from 0 to 10: at most about a thousandth off, and quicker to have.
#[inline(always)]
fn fade(x: f32) -> f32 {
    (0..8).fold(1.0 - x / 256.0, |v, _| v * v)
}

fn about(o: Vec3, r: Quat) -> Affine3A {
    Affine3A::from_translation(o) * Affine3A::from_quat(r) * Affine3A::from_translation(-o)
}

/// How a piece turns by itself: the beak opens, the curl shows us its broad side.
fn hinge(part: Part, pose: &Pose, curl: f32) -> Affine3A {
    match part {
        Part::BeakLow => about(look::JAW, Quat::from_rotation_x(pose.beak * 0.62 + 0.06 * pose.face.smile.min(0.0))),
        Part::BeakTop => about(look::JAW, Quat::from_rotation_x(-pose.beak * 0.18)),
        Part::Tuft => about(look::CURL[0].0, Quat::from_rotation_y(curl)),
        _ => Affine3A::IDENTITY,
    }
}

/// The curl on its head: rings of corners in its hem, rings from its foot to its tip, corners in each.
const HEM: usize = 6;
const RINGS: usize = 21;
const SIDES: usize = 10;

/// Around the foot of the curl what we see edge-on faces us at least this much: its hem and the skin beside it look like one.
const CROWN: f32 = 0.66;

/// How far along the curl one of its corners is: 0 at the foot and in the hem, 1 at the tip.
fn along_curl(i: usize) -> f32 {
    (i / SIDES).saturating_sub(HEM) as f32 / RINGS as f32
}

/// It widens into the flesh it grows out of: the hem lies on both as on one, and ends just below the skin.
fn crest() -> Mesh {
    let mut m = finger(&look::CURL[3..], RINGS - 3, SIDES);
    for (i, p) in m.pos.iter_mut().enumerate() {
        let near = smooth(0.26, 0.10, along_curl(i + HEM * SIDES));
        if near > 0.0 {
            *p = p.lerp(cling(&look::flesh, *p), near);
        }
    }
    let foot = look::CURL[3].0;
    let mut pos: Vec<Vec3> = (0..HEM * SIDES).map(|i| {
        let out = (m.pos[i % SIDES] - foot) * Vec3::new(1.0, 0.0, 1.0);
        let t = 1.0 - (i / SIDES) as f32 / HEM as f32;
        let mut p = foot * (1.0 - t) + out.normalize_or(Vec3::X) * (out.length() * (1.0 - t) + 0.17 * t);
        // Up to where the flesh ends.
        p.y = 1.78;
        for _ in 0..40 {
            p.y -= look::flesh(p) * 0.9;
        }
        p + Vec3::Y * if i < SIDES { -0.008 } else { 0.003 }
    }).collect();
    pos.append(&mut m.pos);
    let s = SIDES as u32;
    let mut idx: Vec<u32> = (0..HEM as u32 * s).flat_map(|a| {
        let b = a / s * s + (a + 1) % s;
        [a, b, b + s, a, b + s, a + s]
    }).collect();
    idx.extend(m.idx.iter().map(|i| i + HEM as u32 * s));
    Mesh::new(pos, idx)
}

/// Where each corner of the curl gets when it hangs its tip: `limp` is how far it has tipped over about `axis` (radians). It
/// loses its own curl, which would close to a ring on the head, and bows instead from its root to its tip, as a flower without
/// water does: every ring a little more than the one before, most of that low down, and nowhere so much that it folds.
fn wilted(rest: &[Vec3], axis: Vec3, limp: f32) -> Vec<Vec3> {
    // What comes after that only closes the tip.
    const END: usize = RINGS - 4;
    let gone = 0.9 * smooth(0.0, 0.8, limp);
    let middle = |r: usize| { let ring = &rest[r * SIDES..rest.len().min((r + 1) * SIDES)]; ring.iter().sum::<Vec3>() / ring.len() as f32 };
    let mut o = rest.to_vec();
    let (mut was, mut now, mut turn) = (middle(HEM), middle(HEM), Quat::IDENTITY);
    for r in 1..=RINGS {
        let c = middle(HEM + r);
        let way = c - was;
        if r <= END {
            // How far it has curled over to the right there. (More than half way round it still goes on.)
            let own = way.x.atan2(way.y);
            let own = if own < -FRAC_PI_2 { own + TAU } else { own };
            let left = 1.0 - (r as f32 - 0.5) / END as f32;
            let bow = 2.2 * (1.0 - left * left * (0.6 + 0.4 * left));
            turn = Quat::from_axis_angle(axis, limp * bow) * Quat::from_rotation_z(gone * own);
        }
        now += turn * way;
        was = c;
        for i in (HEM + r) * SIDES..rest.len().min((HEM + r + 1) * SIDES) {
            o[i] = now + turn * (rest[i] - c);
        }
    }
    o
}

/// How the springs take the flesh along, and how the tail wags, in the duck's own axes. And how much the curl is in somebody's
/// hand (see `Soft::tug`).
struct Swing {
    nodes: [Vec3; NODES],
    wag: Quat,
    tug: f32,
}

impl Swing {
    fn of(pose: &Pose, soft: &Soft, f: &Frame) -> Swing {
        // The springs swing in the stage's axes.
        let back = f.root.matrix3.transpose();
        let mut nodes: [Vec3; NODES] = std::array::from_fn(|k| (back * glam::Vec3A::from(soft.nodes[k].x + soft.lean[k])).into());
        // The rest of that bends its stalk: see `Soft::on`.
        nodes[Node::Tuft as usize] *= 1.0 - soft.bends();
        // The tail turns about its root, also where it is late: only pushed aside, a short one would fold. And it never
        // lies down on the back, where it would look like a wrinkle.
        let late = std::mem::take(&mut nodes[Node::Tail as usize]) * 2.2;
        let turn = |a: f32| 0.7 * (a / 0.7).tanh();
        Swing { nodes, tug: soft.tug(), wag: Quat::from_euler(EulerRot::ZXY, -turn(pose.tail.x * 0.60 + late.x), turn(pose.tail.y * 0.55 + late.z + late.y * 0.5), 0.0) }
    }
    /// Where a spot with these shares in the soft parts goes.
    fn at(&self, rest: Vec3, shares: &[f32; NODES]) -> Vec3 {
        let mut d = Vec3::ZERO;
        for (n, w) in self.nodes.iter().zip(shares) {
            d += *n * *w;
        }
        d + self.wagged(rest, shares[Node::Tail as usize])
    }
    /// How far the tail takes a spot along that belongs to it so much.
    fn wagged(&self, rest: Vec3, share: f32) -> Vec3 {
        if share <= 0.01 {
            return Vec3::ZERO;
        }
        let v = rest - look::TAIL;
        Quat::IDENTITY.lerp(self.wag, share) * v - v
    }
}

/// Nod (+ up), turn (+ to the right of the picture), tilt (+ to the left of the picture).
fn turn(v: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, v.y, -v.x, v.z)
}

impl Bound {
    /// A part with its colours and all that moves it.
    fn new(part: Part, mut mesh: Mesh, shade: &Shade) -> Self {
        let f: &dyn Fn(Vec3) -> f32 = match part {
            Part::BeakTop => &look::beak_top,
            Part::BeakLow => &look::beak_low,
            Part::WingL | Part::WingR => &look::wing,
            Part::FootL | Part::FootR => &look::foot,
            // The curls and the skin are one piece of flesh to the light.
            Part::Skin | Part::Tuft => &look::flesh,
        };
        let one = matches!(part, Part::Skin | Part::Tuft);
        let wing = part == Part::WingL;
        let m = &mut mesh;
        let mut open = Vec::with_capacity(m.pos.len());
        for (i, ((p, n), c)) in m.pos.iter().zip(&m.nrm).zip(&mut m.col).enumerate() {
            let (p, n) = (*p, *n);
            *c = match part {
                Part::Skin => look::plumage(p),
                Part::Tuft => look::curl_colour(along_curl(i)),
                Part::WingL | Part::WingR => look::wing_colour(p, n),
                Part::BeakLow => look::chin(p, n),
                _ => look::horn(p, n),
            };
            // The root of a curl hides in the flesh: it is shaded like the skin over it, so that no seam shows.
            let p = if one && look::skin(p) < -1e-3 { cling(&look::skin, p) } else { p };
            let o = shade.at(p, n);
            open.push(if wing { o + (1.0 - o) * shoulder(p) } else { o });
        }
        blur(m, &mut open, 3);
        let mut dull = vec![];
        for (i, (c, o)) in (0..).zip(m.col.iter_mut().zip(&open)) {
            let pale = look::faded(*c);
            if matches!(part, Part::Tuft | Part::WingL) && (pale - *c).length_squared() > 1e-5 {
                dull.push((i, look::nook(pale, *o)));
            }
            *c = look::nook(*c, *o);
        }
        let head = m.pos.iter().map(|p| match part {
            Part::Skin => headward(*p),
            Part::BeakTop | Part::BeakLow | Part::Tuft => 1.0,
            _ if wing => shoulder(*p),
            _ => footward(*p),
        }).collect();
        let air = m.pos.iter().map(|p| match part {
            Part::Skin => airy(*p),
            // The corners of the beak make the smile.
            Part::BeakTop | Part::BeakLow => (p.x / look::BEAK_HALF).powi(2).min(1.5) * smooth(look::JAW.z + 0.40, look::JAW.z + 0.10, p.z) * 0.045,
            _ => 0.0,
        }).collect();
        let mut front = vec![0.0; m.pos.len()];
        if one || wing || part == Part::BeakTop {
            for (i, ((o, p), n)) in front.iter_mut().zip(&m.pos).zip(&m.nrm).enumerate() {
                // Where the curl grows out of the head is no fold.
                let (fold, _) = bends(if part == Part::Skin { &look::skin } else { f }, *p, *n);
                let (hollow, wide) = look::HOLLOW;
                *o = match part {
                    Part::Skin => rooted(*p) * 0.9 * (-(*p - hollow).length_squared() / (wide * wide)).exp().max(smooth(1.0, 9.0, fold)),
                    // (Skin and hem are to look like one, see `crown`.)
                    Part::Tuft => if i < HEM * SIDES { CROWN } else { 0.0 },
                    // We look along its flat top: what is but a dent there would be a scratch.
                    Part::BeakTop => 0.55 * smooth(0.45, 0.85, n.y),
                    _ => shoulder(*p) * 0.8,
                };
            }
            blur(m, &mut front, 2);
        }
        let fix = m.pos.iter().zip(&m.nrm).zip(front).map(|((p, n), front)| {
            let face = match part {
                Part::Skin | Part::Tuft => gradient(&look::sheen, *p).lerp(*n, 1.0 - rooted(*p)),
                Part::WingL | Part::WingR => gradient(f, *p).lerp(gradient(&look::skin, *p), shoulder(*p)),
                _ => gradient(f, *p),
            };
            let d = face - *n;
            [d.x, d.y, d.z, front]
        }).collect();
        let arms = [1.0, -1.0].map(|m| {
            let own = (0..).zip(&mesh.pos).filter(|(_, p)| part == Part::Skin && p.x * m > 0.0);
            own.map(|(i, p)| (i, shoulder(*p))).filter(|a| a.1 > 0.0).collect()
        });
        // (Not those whose colour goes with the mood.)
        let own = |i: u32| wing && !dull.iter().any(|d| d.0 == i);
        let grown = (0..).zip(&mesh.pos).map(|(i, p)| (i, look::down_wing(*p))).filter(|g| g.1 < 0.26 && own(g.0)).collect();
        // (On the line where the beak is cut only its triangles tell on which side of it a corner is.)
        let beak = matches!(part, Part::BeakTop | Part::BeakLow);
        let mut fore = vec![false; mesh.pos.len()];
        for t in mesh.idx.chunks_exact(3).filter(|t| beak && t.iter().map(|i| look::before_root(mesh.pos[*i as usize])).sum::<f32>() > 0.0) {
            t.iter().for_each(|i| fore[*i as usize] = true);
        }
        let root = mesh.pos.iter().zip(&fore).filter(|_| beak).map(|(p, f)| rooting(*p, *f)).collect();
        Bound { part, pulls: pulls(part, &mesh.pos), mesh, head, air, fix, dull, arms, grown, root }
    }

    /// The same part on the other side of the duck.
    fn mirrored(&self, part: Part) -> Self {
        let mesh = self.mesh.mirrored();
        let fix = self.fix.iter().map(|[x, y, z, front]| [-x, *y, *z, *front]).collect();
        Bound { part, pulls: pulls(part, &mesh.pos), mesh, head: self.head.clone(), air: self.air.clone(), fix, dull: self.dull.clone(), arms: Default::default(), grown: self.grown.clone(), root: Default::default() }
    }

    /// Where each corner is between the first and the last of the bones that move it, and which one is the last.
    fn along(&self) -> (&[f32], usize) {
        match self.part {
            Part::Skin => (&self.head, BENDS - 1),
            Part::FootL | Part::FootR => (&self.head, SLICES),
            _ => (&self.head, 0),
        }
    }

    /// How much a corner goes with each soft part.
    fn shares(&self, i: usize) -> [f32; NODES] {
        self.pulls.each_ref().map(|p| p.iter().find(|w| w.0 == i as u32).map_or(0.0, |w| w.1))
    }

    /// Where its corners are before its joint turns. `undo`: the joint turned backwards, for what must not turn along.
    fn loosen(&self, verts: &mut [Vert], pose: &Pose, swing: &Swing, fingers: &Touched, undo: Mat3A) {
        let four = |v: Vec3A| f32x4::from([v.x, v.y, v.z, 0.0]);
        let splat = f32x4::splat;
        match self.part {
            Part::Skin => {
                let (wide, up) = (f32x4::from([WIDER.x, WIDER.y, WIDER.z, 0.0]), f32x4::from([RAISED.x, RAISED.y, RAISED.z, 0.0]));
                let breath = pose.breath * 0.035;
                for (v, a) in verts.iter_mut().zip(&self.air) {
                    let rest = f32x4::from(v.rest);
                    v.pos = (rest + (rest * wide + up) * splat(a * breath)).to_array();
                }
            }
            Part::BeakTop | Part::BeakLow => {
                let (low, Face { smile, wry, purse, .. }) = (self.part == Part::BeakLow, pose.face);
                // Sad, its corners hang further down than they rise for a smile.
                let smile = if smile < 0.0 { smile * 1.80 } else { smile };
                // A pout: the lower lip stays round under the corners that hang down.
                let follow = if low && smile < 0.0 { 0.45 } else { 1.0 };
                // Crooked, one corner is higher than the other one.
                let [right, left] = [wry, -wry].map(|w| four(undo * Vec3A::Y * (smile * follow + w).clamp(-1.7, 1.2)));
                // Pursed, it is drawn in from both sides.
                let narrow = f32x4::from([1.0 - 0.36 * purse, 1.0, 1.0, 1.0]);
                for (v, c) in verts.iter_mut().zip(&self.air) {
                    v.pos = ((f32x4::from(v.rest) + if v.rest[0] > 0.0 { right } else { left } * splat(*c)) * narrow).to_array();
                }
                if low && wry != 0.0 {
                    let aside = four(undo * Vec3A::X * (wry * 0.035));
                    for v in verts.iter_mut() {
                        v.pos = (f32x4::from(v.pos) + aside * splat(smooth(look::JAW.z, look::JAW.z + 0.25, v.rest[2]))).to_array();
                    }
                }
            }
            _ => verts.iter_mut().for_each(|v| v.pos = v.rest),
        }
        for (s, corners) in swing.nodes.iter().zip(&self.pulls) {
            // Most of the time all is calm. The tail is never among them: see `Swing::of`.
            if s.length_squared() < 1e-9 {
                continue;
            }
            let s = four(undo * Vec3A::from(*s));
            for &(i, w) in corners {
                let p = &mut verts[i as usize].pos;
                *p = (f32x4::from(*p) + s * splat(w)).to_array();
            }
        }
        if self.part == Part::Skin {
            for &(i, w) in &self.pulls[Node::Tail as usize] {
                let v = &mut verts[i as usize];
                v.pos = (f32x4::from(v.pos) + four(swing.wagged(self.mesh.pos[i as usize], w).into())).to_array();
            }
            for (full, node) in pose.cheek.iter().zip([Node::CheekL, Node::CheekR]) {
                if *full != 0.0 {
                    for &(i, w) in &self.pulls[node as usize] {
                        let p = &mut verts[i as usize].pos;
                        *p = (f32x4::from(*p) + four(self.mesh.nrm[i as usize].into()) * splat(0.17 * full * w)).to_array();
                    }
                }
            }
            if pose.gulp > 0.0 && pose.gulp < 1.0 {
                for ((v, p), n) in verts.iter_mut().zip(&self.mesh.pos).zip(&self.mesh.nrm) {
                    v.pos = (f32x4::from(v.pos) + four((*n).into()) * splat(swallowed(pose.gulp, *p))).to_array();
                }
            }
            if pose.belly > 0.0 {
                for ((v, p), n) in verts.iter_mut().zip(&self.mesh.pos).zip(&self.mesh.nrm) {
                    v.pos = (f32x4::from(v.pos) + four((*n).into()) * splat(stuffed(pose.belly, *p))).to_array();
                }
            }
        }
        // (Less than anybody can see is nothing: so short a way does not even point anywhere.) Fingers that draw at it straighten
        // it.
        let tuft = pose.tuft * (1.0 - swing.tug);
        if self.part == Part::Tuft && tuft.length() > 1e-6 {
            let (axis, limp): (Vec3, f32) = ((undo * Vec3A::new(tuft.y, 0.0, -tuft.x).normalize()).into(), tuft.length());
            for ((v, p), rest) in verts.iter_mut().zip(wilted(&self.mesh.pos, axis, limp)).zip(&self.mesh.pos) {
                v.pos = (f32x4::from(v.pos) + four((p - *rest).into())).to_array();
            }
        }
        if pose.swell != Default::default() {
            self.swells(verts, pose);
        }
        if !fingers.calm() {
            for (v, p) in verts.iter_mut().zip(&self.mesh.pos) {
                v.pos = (f32x4::from(v.pos) + four(undo * Vec3A::from(fingers.give(*p)))).to_array();
            }
        }
    }
    /// Blown up from where it grows out of the body: a foot from the ground, a wing from its shoulder.
    #[optimize(size)]
    fn swells(&self, verts: &mut [Vert], pose: &Pose) {
        let s = &pose.swell;
        let m = if matches!(self.part, Part::WingL | Part::FootL) { 1.0 } else { -1.0 };
        let i = usize::from(m < 0.0);
        let side = Vec3::new(m, 1.0, 1.0);
        for (v, (rest, out)) in verts.iter_mut().zip(self.mesh.pos.iter().zip(&self.mesh.nrm)) {
            let at = Vec3::from_slice(&v.pos);
            let by = match self.part {
                // (Rubber gets thick before it gets long.)
                Part::FootL | Part::FootR => (at - Vec3::new(0.27, 0.0, 0.06) * side) * Vec3::new(0.86, 1.95, 0.86) * s.foot[i] + *out * Vec3::new(1.0, out.y.max(0.0), 1.0) * 0.035 * s.foot[i],
                Part::WingL | Part::WingR => ((at - look::SHOULDER * side) + *out * 0.05) * s.wing[i],
                Part::Tuft => (at - look::CURL[2].0) * s.tuft * smooth(1.85, 1.95, rest.y) + *out * 0.055 * s.tuft * smooth(1.86, 2.02, rest.y),
                Part::Skin => {
                    let tail = tail(*rest);
                    let ball = if s.ball > 0.0 {
                        // The trunk, and that is where the neck was, too.
                        let q = *rest - Vec3::new(0.0, 0.66, 0.0);
                        (q.normalize_or_zero() * 0.93 - q) * smooth(1.04, 0.74, rest.y) * s.ball
                    } else { Vec3::ZERO };
                    ((*rest - look::TAIL) + *out * 0.10) * s.tail * tail * tail + ball + *rest * Vec3::new(1.0, 0.0, 1.0) * young(rest.y) * (s.young * (1.0 - s.ball))
                }
                _ => continue,
            };
            // (What grows out of its sides comes along with them.)
            let by = match self.part {
                Part::WingL | Part::WingR => by - Vec3::X * (0.02 * m * s.young),
                Part::FootL | Part::FootR => by - Vec3::X * (0.04 * m * s.young),
                _ => by,
            };
            v.pos[..3].copy_from_slice(&(at + by).to_array());
        }
    }
}

/// So much wider round the middle it was when it had just hatched: narrow at its belly, and no neck to speak of.
fn young(y: f32) -> f32 {
    0.07 * smooth(0.48, 0.74, y) * smooth(1.04, 0.80, y) - 0.14 * smooth(0.74, 0.36, y)
}

/// A breath draws the trunk out by this much of its width and depth, and lifts it: most in the belly.
const WIDER: Vec3 = Vec3::new(1.4, 0.0, 1.6);
const RAISED: Vec3 = Vec3::new(0.0, 0.35, 0.16);
fn airy(p: Vec3) -> f32 {
    (-(p - Vec3::new(0.0, 0.52, 0.10)).length_squared() / 0.30).exp()
}

/// How much a spot goes with a soft part.
fn share(k: usize, p: Vec3) -> f32 {
    let (c, reach) = look::NODES[k];
    if k == Node::Tail as usize { tail(p) } else { (-(p - c).length_squared() / (2.0 * reach * reach)).exp() }
}

/// For each soft part the corners that go with it, and how much. What moves less than a hair is left out.
fn pulls(part: Part, spots: &[Vec3]) -> [Vec<(u32, f32)>; NODES] {
    std::array::from_fn(|k| {
        let own = match k {
            k if k == Node::WingL as usize => part == Part::WingL,
            k if k == Node::WingR as usize => part == Part::WingR,
            k if k == Node::FootL as usize => part == Part::FootL,
            k if k == Node::FootR as usize => part == Part::FootR,
            k if k == Node::Beak as usize => part == Part::BeakTop || part == Part::BeakLow,
            k if k == Node::Tuft as usize => part == Part::Tuft,
            k if k == Node::Head as usize => matches!(part, Part::Skin | Part::BeakTop | Part::BeakLow | Part::Tuft),
            _ => matches!(part, Part::Skin | Part::BeakTop | Part::BeakLow),
        };
        if own { spots.iter().enumerate().map(|(i, p)| (i as u32, share(k, *p))).filter(|w| w.1 > 0.004).collect() } else { vec![] }
    })
}

/// How much light gets to a spot while the duck stands still.
struct Shade {
    skin: Field<'static>,
    /// Upper beak, wing and foot: they throw shade on what is close to them.
    near: [Field<'static>; 3],
}

impl Shade {
    /// How far something may be away and still take light.
    const REACH: f32 = 0.22;

    /// `spots`: all that will be asked for. `near`: those of the upper beak, of a wing, of a foot.
    fn new(spots: &[Vec3], [beak, wing, foot]: [&[Vec3]; 3]) -> Self {
        let spots: Vec<Vec3> = spots.iter().map(|p| half(*p)).collect();
        // From further away than this they take no light.
        let near = |f, spots, step| Field::new(f, spots, Self::REACH * 0.65, step);
        Shade {
            skin: Field::new(&look::skin, &spots, Self::REACH + 0.05, 0.06),
            near: [near(&look::beak_top, beak, 0.020), near(&look::wing, wing, 0.05), near(&look::foot, foot, 0.05)],
        }
    }

    /// `skin` and `near`: how far those are away from p. The first number is without the limbs: they move away from where
    /// they rest, and their shade must not stay behind as a black stain.
    fn nearest(p: Vec3, skin: f32, [beak, wing, foot]: [f32; 3]) -> [f32; 2] {
        // The beak shades only what is close to it: no stain on the chest.
        let own = skin.min(beak + 0.03 + (1.0 - p.y).max(0.0) * 3.0);
        [own, own.min(wing).min(foot)]
    }

    fn at(&self, p: Vec3, n: Vec3) -> f32 {
        // Most spots are far from all of them.
        let near = self.near.each_ref().map(|f| f.near(half(p), Self::REACH));
        Self::sum(&|p| {
            let p = half(p);
            let away = |k: usize| if near[k] { self.near[k].find(p).map_or(f32::MAX, |f| f.1) } else { f32::MAX };
            Self::nearest(p, self.skin.slope(p).1, [away(0), away(1), away(2)])
        }, p, n)
    }

    fn sum(nearest: &dyn Fn(Vec3) -> [f32; 2], p: Vec3, n: Vec3) -> f32 {
        let [own, all] = occlusions(nearest, p, n, Self::REACH);
        own * 0.62 + all * 0.38
    }
}

/// The duck is the same on both sides: what is known of one is known of the other.
fn half(p: Vec3) -> Vec3 {
    Vec3::new(p.x.abs(), p.y, p.z)
}

impl Rig {
    pub fn new() -> Self {
        Self::of(1.0)
    }
    /// The same duck of fewer and larger triangles, for one that is seen small, among many (town/pool/): `fine` of 1 has so many along
    /// every edge as ours, half of that a quarter of them all.
    pub fn of(fine: f32) -> Self {
        let cells = |n: usize| ((n as f32 * fine).round() as usize).max(4);
        let grid = |f, part: Part| {
            let w = &look::GRIDS[part as usize];
            wrap(f, w.center, w.stretch, cells(w.cells), w.relax)
        };
        let w = &look::GRIDS[Part::Skin as usize];
        let both = |[x, y]: [f32; 2]| [Slide::on([x, y]), Slide::on([-x, y])];
        let slides = [both(look::EYE), both(look::CHEEK)];
        // An eye is painted pixel by pixel, wherever a triangle touches it: there they are small.
        let eyes = [0, 1].map(|i| slides[0][i].at(0.0));
        let around = |t: [Vec3; 3]| t[0].z > ASIDE && eyes.iter().any(|e| meets(t.map(|p| e.at(p)), [-0.15, 0.15, -0.17, 0.17]));
        let skin = wrap_limb(&look::skin, &look::bare, look::TAIL_LIMB, w.center, w.stretch, cells(w.cells), w.relax).finer(&around, &|p| cling(&look::skin, p));
        // Of the beak what is deep in the head is left out, but for what is seen from the side (see `rooting`).
        let deep = |p: Vec3| look::skin(p) < -0.06 && look::before_root(p) < 0.0;
        let cut = |f: &dyn Fn(Vec3) -> f32, m: Mesh| m.parted(&look::before_root, &|p| cling(f, p)).shell(&deep);
        let meshes = [
            (Part::Skin, skin),
            (Part::BeakTop, cut(&look::beak_top, grid(&look::beak_top, Part::BeakTop))),
            (Part::BeakLow, cut(&look::beak_low, grid(&look::beak_low, Part::BeakLow))),
            (Part::WingL, grid(&look::wing, Part::WingL)),
            (Part::FootL, grid(&look::foot, Part::FootL)),
            (Part::Tuft, crest()),
        ];
        let spots: Vec<Vec3> = meshes.iter().flat_map(|(_, m)| &m.pos).copied().collect();
        let shade = Shade::new(&spots, [1, 3, 4].map(|i: usize| &meshes[i].1.pos[..]));
        let (mut parts, mut close) = (Vec::new(), Vec::new());
        for (part, m) in meshes {
            let touches = |p: &Vec3| part != Part::Skin || shade.near.iter().any(|f| f.near(half(*p), 0.12));
            close.extend(m.pos.iter().map(|p| touches(p) as u8 as f32));
            parts.push(Bound::new(part, m, &shade));
            // The limbs on the left of the picture are mirror images of the others.
            if let Some(twin) = match part { Part::WingL => Some(Part::WingR), Part::FootL => Some(Part::FootR), _ => None } {
                parts.push(parts[parts.len() - 1].mirrored(twin));
                close.resize(close.len() + parts[parts.len() - 1].mesh.pos.len(), 1.0);
            }
        }
        let mut rig = Rig {
            parts,
            eyes: [slides[0][0].at(0.0), slides[0][1].at(0.0)],
            sight: Sight::default(),
            cheeks: [slides[1][0].at(0.0), slides[1][1].at(0.0)],
            slides,
            balls: [Ball::paint(&light::SOFT), Ball::paint(&light::SATIN), Ball::paint(&light::GLOSSY)],
            plume: Ball::plume(),
            colours: look::colours(),
            verts: vec![],
            idx: vec![],
            mats: vec![],
            paints: vec![],
            duck: (0, 0),
            frame: Frame::default(),
            zones: vec![],
            gentle: vec![],
            calm: vec![],
            sides: vec![],
            edge: vec![],
            under: 0,
            rump: vec![],
            open: vec![],
            brink: vec![],
            front: vec![],
            lined: vec![],
            posts: vec![],
            rim: vec![],
            roots: vec![],
            ends: vec![],
            away: vec![],
            spread: Default::default(),
            inner: vec![],
            lines: vec![],
            pulled: false,
            close,
            facial: Default::default(),
            beside: vec![],
            beyond: vec![],
            near: [0.0; 2],
            curl: 0.0,
            lies: [0.0; 2],
            hangs: [0.0; 2],
            lifts: [0.0; 2],
            backs: [0.0; 2],
            tucked: 0.0,
            over: [0.0; 4],
            moves: [[0.0; 2]; 2],
            lips: vec![],
            chin: Default::default(),
            pout: 1.0,
            above: 0.0,
            down: Vec2::Y,
            depths: vec![],
            trunk: Oval::default(),
            flanks: Default::default(),
            worn: [0.0; 2],
            casts: Default::default(),
            cast: [[0.0; 2]; 2],
            pits: vec![],
            crown: vec![],
            throat: vec![],
            right: Vec3::X,
            stamps: vec![],
            last: Shown::default(),
            moved: vec![],
            stride: None,
            twitch: 0.0,
            daylight: 1.0,
            pale: 0.0,
            faded: 0.0,
            reach: [Reach::default(); 2],
            arms: [Arm::default(); 2],
            hooks: [Fastener::default(); HOOKS],
            small: vec![],
            rims: vec![],
            click: None,
            lamp: None,
            shades: 0,
            seen: None,
            level: None,
            border: None,
            whole: OnceCell::new(),
        };
        rig.hooks = rig.fasteners();
        rig.arms = [rig.arm(Part::WingL), rig.arm(Part::WingR)];
        rig.small = rig.smalls();
        for b in &rig.parts {
            let base = rig.verts.len() as u32;
            for (p, c) in b.mesh.pos.iter().zip(&b.mesh.col) {
                rig.verts.push(Vert { col: [c.x, c.y, c.z, 0.0], rest: [p.x, p.y, p.z, 0.0], ..Default::default() });
            }
            rig.idx.extend(b.mesh.idx.iter().map(|i| i + base));
            rig.mats.extend(std::iter::repeat_n(b.part as u8, b.mesh.idx.len() / 3));
        }
        rig.duck = (rig.verts.len(), rig.idx.len());
        rig.sides = sides(&rig.idx, rig.verts.len());
        // What of the beak lies before the cut at its root (see `rooting`)? At the corners of the mouth and under the chin that
        // cut comes out of the head, once it turns to us.
        let fore: Vec<bool> = rig.parts.iter().flat_map(|b| (0..b.mesh.pos.len()).map(|i| b.root.get(i).is_some_and(|r| *r >= 0.0))).collect();
        let comes_out = |low: bool, p: Vec3| p.x.abs() > 0.5 * look::BEAK_HALF || low && p.y < 1.04;
        // What lies deep inside of something else never has an outline. Of the skin and the curl such sides are kept, last
        // of all: `fold` wants the whole way round them.
        let spots = rig.parts.iter().flat_map(|b| b.mesh.pos.iter().map(|p| (b.part, *p)));
        let deep: Vec<bool> = spots.zip(&fore).map(|((part, p), fore)| buried(part, p) && !(*fore && comes_out(part == Part::BeakLow, p))).collect();
        let hidden = |s: &[u16; 4]| deep[s[0] as usize] || deep[s[1] as usize];
        let under: Vec<[u16; 4]> = rig.sides.iter().filter(|s| hidden(s) && rig.mats[s[2] as usize] <= TUFT).copied().collect();
        rig.sides.retain(|s| !hidden(s));
        // The beak has one as well where it comes out of the head: along the sides that only one triangle before the cut has.
        let beak = rig.idx.chunks_exact(3).zip(&rig.mats).zip(0u16..).filter(|((t, _), _)| fore[t[0] as usize]);
        let ways: Vec<([u16; 3], u8)> = beak.flat_map(|((t, m), k)| [[0, 1], [1, 2], [2, 0]].map(|[a, b]| ([t[a] as u16, t[b] as u16, k], *m))).collect();
        let back: std::collections::HashSet<[u16; 2]> = ways.iter().map(|(s, _)| [s[1], s[0]]).collect();
        rig.brink = ways.into_iter().filter(|(s, m)| {
            !back.contains(&[s[0], s[1]]) && comes_out(*m == Part::BeakLow as u8, Vec3::from_slice(&rig.verts[s[0] as usize].rest))
        }).map(|s| s.0).collect();
        let first = rig.parts[0].mesh.pos.len() as u32;
        let roots = rig.parts[1..=2].iter().flat_map(|b| b.root.iter().map(|root| (*root, b.part == Part::BeakLow)));
        rig.lips = (first..).zip(roots).filter(|(_, (root, _))| *root >= 0.0).map(|(i, (_, low))| {
            let p = Vec3::from_slice(&rig.verts[i as usize].rest);
            let ends = smooth(0.55, 0.80, p.x.abs() / look::BEAK_HALF);
            let chin = if low { smooth(1.05, 1.02, p.y) * smooth(0.12, 0.04, look::before_root(p)) } else { 0.0 };
            // (Its top, up to where the upper half covers it.)
            let red = if low { rooting(p, true) * smooth(1.050, 1.075, p.y) * smooth(0.22, 0.14, look::before_root(p)) } else { 0.0 };
            (i, ends.max(chin), red)
        }).filter(|l| l.1.max(l.2) > 0.0).collect();
        let low = first + rig.parts[1].mesh.pos.len() as u32;
        let chin = |own: &dyn Fn(Vec3) -> bool| (low..).zip(&rig.parts[2].mesh.pos).filter(|(_, p)| p.y < 1.05 && own(**p)).map(|c| c.0).collect();
        rig.chin = [chin(&|p| p.x.abs() > 0.10 && look::before_root(p).abs() < 1e-3), chin(&|p| look::before_root(p) > 0.12)];
        rig.under = rig.sides.len();
        rig.sides.extend(under);
        // (Its first ring; the curl is the last piece.)
        let last = rig.mats.iter().position(|m| *m == TUFT).unwrap_or(0);
        let ring = rig.verts.len() - rig.parts.last().map_or(0, |b| b.mesh.pos.len()) + SIDES;
        rig.open = (last..rig.mats.len()).map(|t| [rig.idx[t * 3] as u16, rig.idx[t * 3 + 1] as u16, t as u16]).filter(|s| (s[0].max(s[1]) as usize) < ring).collect();
        let tail = |i: &u32| Vec3::from_slice(&rig.verts[*i as usize].rest).distance(look::DRAKE[4].0) < 0.75;
        rig.rump = (0..).zip(rig.parts[0].mesh.idx.chunks_exact(3)).filter(|(_, t)| t.iter().any(tail)).map(|(k, _)| k).collect();
        rig.posts = vec![0; rig.verts.len()];
        rig.roots = (0..rig.verts.len() as u16).collect();
        let skin = &rig.parts[0].mesh;
        // Does the skin itself bend sharply there, as around the tail?
        rig.zones = skin.idx.chunks_exact(3).map(|t| if flat(skin, t) < 0.94 { SHARP } else { 0 }).collect();
        rig.calm = rig.parts[1..].iter().flat_map(|b| b.mesh.idx.chunks_exact(3).map(|t| match b.part {
            Part::WingL | Part::WingR => flat(&b.mesh, t) > 0.80 && !lined(&b.mesh, t, |p| look::quills(p, 0.05) != Vec3::ONE),
            Part::FootL | Part::FootR => !lined(&b.mesh, t, |p| look::furrows(p, 0.05) > 0.0),
            Part::BeakTop | Part::BeakLow => false,
            _ => true,
        })).collect();
        rig.facial = [1.0, -1.0].map(|m| Facial::on(skin, m));
        rig.flanks = [1.0, -1.0].map(|m| {
            let near = |p: &Vec3| p.distance(look::SHOULDER * Vec3::new(m, 1.0, 1.0)) < 0.40;
            (0..).zip(&skin.pos).filter(|(_, p)| near(p)).map(|(i, _)| i).collect()
        });
        rig.casts = [1.0, -1.0].map(|m| (0..).zip(&skin.pos).filter(|(_, p)| p.x * m > 0.0).map(|(i, p)| (i, shades(half(*p)))).filter(|c| c.1.iter().any(|s| *s > 0.0)).collect());
        let some = |own: &dyn Fn(Vec3) -> bool| (0..).zip(&skin.pos).filter(|(_, p)| own(**p)).map(|(i, _)| i).collect();
        rig.crown = some(&|p| p.y > 1.6 && p.x.hypot(p.z) < 0.62);
        rig.throat = some(&|p| throat(p) > 0.0 && p.z > 0.0);
        (rig.beside, rig.beyond) = (vec![0; skin.pos.len()], vec![0; skin.pos.len()]);
        (0..2).for_each(|i| rig.land(i));
        rig
    }

    /// A darker room is also a warmer one.
    fn night(&self) -> f32x4 {
        let c = Vec3::new(0.80, 0.62, 0.50).lerp(Vec3::ONE, self.daylight);
        f32x4::from([c.x, c.y, c.z, 0.0])
    }

    fn smalls(&self) -> Vec<Small> {
        let corners = |parts: &[Part], own: &dyn Fn(Vec3) -> bool| {
            let (mut all, mut base) = (vec![], 0);
            for b in &self.parts {
                if parts.contains(&b.part) {
                    all.extend(b.mesh.pos.iter().enumerate().filter(|(_, p)| own(**p)).map(|(i, p)| (base + i as u32, *p)));
                }
                base += b.mesh.pos.len() as u32;
            }
            // Those that stick out furthest, some way or other, tell as much as all of them.
            const WAYS: usize = 60;
            let mut ids: Vec<u32> = (0..WAYS)
                .filter_map(|k| {
                    let (z, a) = (1.0 - (2 * k + 1) as f32 / WAYS as f32, k as f32 * 2.399_963);
                    let way = Vec3::new(a.cos(), a.sin(), 0.0) * (1.0 - z * z).sqrt() + Vec3::Z * z;
                    all.iter().max_by(|a, b| a.1.dot(way).total_cmp(&b.1.dot(way))).map(|c| c.0)
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let mut all = vec![Small(corners(&[Part::BeakTop, Part::BeakLow], &|_| true), 4.0), Small(corners(&[Part::Skin], &|p| tail(p) > 0.8), 6.0)];
        all.extend([Part::WingL, Part::WingR, Part::FootL, Part::FootR].map(|p| Small(corners(&[p], &|_| true), 6.0)));
        // Not the hem that it grows out of.
        all.push(Small(corners(&[Part::Tuft], &|p| p.y > look::CURL[3].0.y), 6.0));
        all
    }

    /// Clicks land where the picture is not transparent. Beak, wings, feet, curl and tail are small and hard to hit, so each
    /// gets a rim that is not quite: nobody sees it, but it holds a click. After `bend`. `px`: this screen's pixels to one at
    /// 100%. `again`: `out` still has the last rim, which goes first. `click`: a place that holds clicks besides, and how far
    /// around, whatever has moved away from there (`Hand::clicked`). Gives the part of it where it may be another one.
    pub fn rim(&mut self, out: &mut Canvas, px: f32, again: bool, click: Option<(Vec2, f32)>) -> Block {
        // (Nothing that is drawn is as pale.)
        const PALE: [u8; 4] = [0, 0, 0, 1];
        let old = std::mem::take(&mut self.rims);
        for r in old.iter().filter(|_| again) {
            if let Some(row) = out.px.get_mut(r.clone()) {
                row.iter_mut().filter(|p| **p == PALE).for_each(|p| *p = [0; 4]);
            }
        }
        // How far a thing reaches in eight directions, there and back: that is outline enough.
        const N: usize = 8;
        let way: [(f32, f32); N] = std::array::from_fn(|k| (k as f32 * std::f32::consts::PI / N as f32).sin_cos());
        for Small(ids, wide) in &self.small {
            let (mut low, mut high) = ([f32::MAX; N], [f32::MIN; N]);
            for &i in ids {
                let p = self.verts[i as usize].pos;
                for k in 0..N {
                    let d = p[0] * way[k].1 + p[1] * way[k].0;
                    (low[k], high[k]) = (low[k].min(d), high[k].max(d));
                }
            }
            let wide = wide * px;
            // Never up to the border of the picture: whatever is there looks cut off.
            let rows = (low[N / 2] - wide).max(1.0) as usize..((high[N / 2] + wide).max(0.0) as usize).min(out.h.saturating_sub(1));
            for y in rows {
                let at = y as f32 + 0.5;
                let (mut from, mut to) = (1.0, out.w as f32 - 1.0);
                for k in (0..N).filter(|k| *k != N / 2) {
                    let (s, c) = way[k];
                    let (a, b) = ((low[k] - wide - at * s) / c, (high[k] + wide - at * s) / c);
                    (from, to) = (a.min(b).max(from), a.max(b).min(to));
                }
                if from < to {
                    let row = y * out.w + from as usize..y * out.w + to as usize;
                    out.px[row.clone()].iter_mut().for_each(|p| p[3] = p[3].max(PALE[3]));
                    self.rims.push(row);
                }
            }
        }
        self.click = click;
        if let Some((mid, far)) = click {
            for y in (mid.y - far).max(1.0) as usize..((mid.y + far).max(0.0) as usize).min(out.h.saturating_sub(1)) {
                let half = (far * far - (y as f32 + 0.5 - mid.y).powi(2)).max(0.0).sqrt();
                let (from, to) = ((mid.x - half).max(1.0), (mid.x + half).min(out.w as f32 - 1.0));
                if from < to {
                    let row = y * out.w + from as usize..y * out.w + to as usize;
                    out.px[row.clone()].iter_mut().for_each(|p| p[3] = p[3].max(PALE[3]));
                    self.rims.push(row);
                }
            }
        }
        if old == self.rims {
            return [0; 4];
        }
        let w = out.w.max(1);
        old.iter().chain(&self.rims).fold([0; 4], |p, r| join(p, [r.start % w, r.start / w, r.start % w + r.len(), r.start / w + 1]))
    }

    /// Lets eyes and cheeks slide a little over the skin as the head turns away from us: seen from the side, the near eye
    /// moves into the cheek and stays a whole eye, not a slit at the rim; the far one gets out from behind the beak. The
    /// curl on the head shows us its broad side wherever the head turns, like a mouse in a cartoon its ears.
    fn face(&mut self, view: &Mat3A) {
        // Where we are, as the head sees it.
        let f = &self.frame;
        let head = *view * f.neck.matrix3 * Mat3A::from_quat(f.turn);
        let us = Vec3::from(head.transpose() * Vec3A::Z).normalize_or(Vec3::Z);
        (self.above, self.down) = (us.y, Vec2::new(-head.y_axis.x, head.y_axis.y).normalize_or_zero());
        let around = us.x.atan2(us.z);
        self.curl = around * (0.85 + 0.15 * smooth(2.0, PI, around.abs()));
        let right = Vec3::new(us.z, 0.0, -us.x).normalize_or(Vec3::X);
        self.right = right;
        for i in 0..2 {
            // How far around the head we are: 0 in front, 1 at its own side, below 0 at the other one. From behind
            // everything goes home.
            let near = around * [1.0, -1.0][i] / FRAC_PI_2;
            let near = near * smooth(1.45, 1.2, near.abs());
            if (near - self.near[i]).abs() < 1e-4 {
                continue;
            }
            self.near[i] = near;
            let far = smooth(0.20, 0.65, -near) - 2.6 * smooth(0.64, 0.80, -near);
            let slide = |to: f32, away: f32| if near > 0.0 { to * near * near } else { -away * far };
            let mut e = self.slides[0][i].at(slide(0.40, 0.26));
            // The one further away is a little smaller, and higher: clear of the beak.
            let off = smooth(0.05, 0.40, -near);
            e.c.y += 0.050 * off;
            (e.t, e.b) = (e.t * (1.0 + 0.06 * off), e.b * (1.0 + 0.06 * off));
            // It also turns towards us, and stays upright.
            let a = 0.6 * smooth(0.2, 0.9, near);
            if a > 0.0 {
                e.t = e.t.lerp(right, a).normalize();
                e.b = e.b.lerp(Vec3::Y, a).normalize();
            }
            self.eyes[i] = e;
            self.cheeks[i] = self.slides[1][i].at(slide(0.25, 0.0));
            self.land(i);
        }
    }

    /// Finds the triangles that eye, brow and cheek of one side of its head lie on now.
    fn land(&mut self, i: usize) {
        let skin = &self.parts[Part::Skin as usize].mesh;
        let (eye, cheek) = (&self.eyes[i], &self.cheeks[i]);
        let [w, h, _] = look::BLUSH;
        let blush = [w * -1.6, w * 1.6, h * -1.6, h * 1.6];
        let all = [-REACH[0], REACH[0], -REACH[1], REACH[1]];
        let own = &mut self.facial[i];
        for (c, at) in own.corners.iter().zip(&mut own.spots) {
            let p = skin.pos[*c as usize];
            let e = eye.at(p);
            *at = e;
            self.beside[*c as usize] = beside(e, EYE) | beside(e, BROW) << 4 | beside(cheek.at(p), blush) << 8 | nook(e) << 12 | beside(e, all) << 16;
        }
        let bits = [(EYES & 1 << i, 0xF00F), (BROWS & 4 << i, 0xF0), (BLUSH, 0xF00), (ROUND[i], 0xF0000)];
        for t in &own.triangles {
            let k = &skin.idx[*t as usize * 3..][..3];
            let same = self.beside[k[0] as usize] & self.beside[k[1] as usize] & self.beside[k[2] as usize];
            let on = bits.iter().fold(0, |o, (bit, sides)| if same & sides == 0 { o | bit } else { o });
            self.zones[*t as usize] = self.zones[*t as usize] & SHARP | on;
        }
    }

    /// Where the anchors of the soft parts are for a pose: what the springs hang on (see Soft::step).
    pub fn anchors(pose: &Pose) -> [Vec3; NODES] {
        let f = Frame::of(pose, None);
        let mut o = [Vec3::ZERO; NODES];
        for (k, (c, _)) in look::NODES.iter().enumerate() {
            let head = matches!(k, 0 | 2 | 3 | 6 | 11);
            let m = if head { f.head } else if k == 9 || k == 10 { Affine3A::IDENTITY } else { f.body };
            o[k] = f.root.transform_point3(m.transform_point3(*c));
        }
        o
    }

    /// Where a spot of the duck at rest is on the stage in a pose (without the wobble).
    pub fn place(pose: &Pose, rest: Vec3) -> Vec3 {
        Frame::of(pose, None).place(rest)
    }
    /// The same with head and trunk drawn out of shape as they are just now.
    pub fn drawn(pose: &Pose, soft: &Soft, rest: Vec3) -> Vec3 {
        Frame::of(pose, Some(soft)).place(rest)
    }

    /// Where the tip of a wing is on the stage in a pose (without the wobble). 0: the one on the right of the picture.
    pub fn tip(pose: &Pose, i: usize) -> Vec3 {
        let f = Frame::of(pose, None);
        let hand = look::NODES[Node::WingL as usize + i].0;
        let p = f.limb(pose, [Part::WingL, Part::WingR][i]).map_or(hand, |m| m.transform_point3(hand));
        f.root.transform_point3(p * f.squash)
    }

    /// What has to stand in the pose for a foot that is to be moved just so far: by itself a lifted one comes out in front of
    /// the belly (see `Frame::step`).
    pub fn just(at: Vec3) -> Vec3 {
        at - Vec3::Z * (at.y.max(0.0) * STEP)
    }

    /// Bends the duck.
    pub fn bend(&mut self, pose: &Pose, soft: &Soft, cam: &Cam) {
        self.strip();
        // Who lights it in another way or covers a part of it says so for every picture.
        self.lamp = None;
        (self.seen, self.level, self.border, self.whole) = (None, None, None, OnceCell::new());
        if self.faded != self.pale {
            self.faded = self.pale;
            let mut first = 0;
            for b in &self.parts {
                for (i, dull) in &b.dull {
                    let c = b.mesh.col[*i as usize].lerp(*dull, self.pale);
                    self.verts[first + *i as usize].col[..3].copy_from_slice(&c.to_array());
                }
                first += b.mesh.pos.len();
            }
        }
        let f = Frame::of(pose, Some(soft));
        self.frame = f;
        let four = |v: Vec3A| f32x4::from([v.x, v.y, v.z, 0.0]);
        let splat = f32x4::splat;
        let swing = self.swing(pose, soft, &f);
        // From the duck to what the camera sees; and how each part is turned to it.
        let tilt = Affine3A::from_rotation_x(cam.tilt);
        let stage = tilt * f.root * Affine3A::from_scale(f.squash);
        let view = tilt.matrix3 * f.root.matrix3;
        self.face(&view);
        self.pits.clear();
        self.pits.extend(soft.pits().map(|(at, out, deep)| {
            let turned = view * f.nape(headward(at)).matrix3;
            let lit = Vec3::from(turned.transpose() * Vec3A::from(light::WINDOW));
            // (One that is only half as deep is more than half as dark: or nobody would see it swing.)
            let much = deep.signum() * 1.125 * (1.0 - (-2.2 * deep.abs()).exp());
            Pit { at, lit: lit.reject_from_normalized(out).normalize_or_zero(), much }
        }));
        let skin = soft.on(Part::Skin);
        self.pulled = !skin.calm() || pose.tuft != Vec2::ZERO;
        self.sight = Sight::new(&pose.face, self.eyes.map(|e| face::Lens::fit(|q| {
            // (Only what is done to the flesh: that the one further away is larger is no stretch that it would resist.)
            let p = e.c + e.t.normalize() * q.x + e.b.normalize() * q.y;
            let p = cam.see(f.root.transform_point3(f.head.transform_point3(p + skin.give(p)) * f.squash));
            Vec3::new(p[0] / cam.unit, -p[1] / cam.unit, p[2])
        }, cam.unit)));
        // How each part is turned to us, bone by bone, and which of them is the last.
        let mut turns = [([Mat3A::IDENTITY; BENDS], 0); PARTS];
        let hoses = [0, 1].map(|i| self.hose(i, pose, &f));
        // (Where it does not hold something.)
        let idle = self.reach.each_ref().map(|r| 1.0 - r.grip.clamp(0.0, 1.0));
        let moved = [0, 1].map(|i| pose.wing[i].raise.abs().max(pose.wing[i].swing.abs()));
        self.lies = [0, 1].map(|i| idle[i] * smooth(0.0, 0.4, f.beside(&pose.wing[i], [1.0, -1.0][i])));
        self.lifts = [0, 1].map(|i| idle[i] * smooth(0.15, 0.60, moved[i]) * (1.0 - self.lies[i]));
        // One that is lifted off a side that is turned to us comes out of it before the body. So does one that points at us, but
        // for the one beyond the body.
        let ways = [0, 1].map(|i| f.points(pose, i));
        self.moves = [0, 1].map(|i| {
            let (ours, [up, to_us]) = (f.us.x * [1.0, -1.0][i], ways[i]);
            // With both of them up it flaps, and they beat many times a second: there one has to point at us more clearly.
            let flaps = smooth(0.24, 0.34, pose.wing[1 - i].raise);
            let ahead = smooth(0.15 + 0.25 * flaps, 0.45 + 0.20 * flaps, to_us) * smooth(-0.35, -0.10, ours);
            let much = idle[i] * smooth(0.10, 0.45, moved[i]) * ahead.max(smooth(0.0, 0.4, f.facing([1.0, -1.0][i])));
            // (Before the cheek only one that points up: else it comes out from behind it. So it does when it points straight at us,
            // the sooner the lower it is, for then its root is far behind the cheek. And so do those that flap: from beat to beat
            // they would come and go before its face.)
            [much, much * smooth(0.12, 0.28, up) * smooth(0.15, 0.28, up + 4.0 * (0.70 - to_us)) * (1.0 - flaps)]
        });
        self.hangs = [0, 1].map(|i| idle[i] * smooth(0.9, 0.3, moved[i]));
        let trunk = f.root * Affine3A::from_scale(f.squash) * f.body;
        self.backs = self.reach.each_ref().map(|r| smooth(0.6, 1.0, r.grip) * smooth(0.0, -0.3, trunk.inverse().transform_point3(r.to).z));
        self.trunk = Oval::seen(cam, trunk, look::TRUNK[0], look::TRUNK[1]);
        let (mut first, mut still) = (0, vec![]);
        for b in &self.parts {
            let hinge = hinge(b.part, pose, self.curl);
            let limb = matches!(b.part, Part::WingL | Part::WingR | Part::FootL | Part::FootR);
            // The bones that move it: a corner lies somewhere between the first and the last.
            let (along, last) = b.along();
            let bones: [Affine3A; BENDS] = std::array::from_fn(|i| {
                let x = i as f32 / last.max(1) as f32;
                match b.part {
                    _ if i > last => Affine3A::IDENTITY,
                    _ if limb || b.part == Part::Skin => f.bone(pose, b.part, x),
                    _ => f.head * hinge,
                }
            });
            let hose = match b.part {
                Part::WingL => hoses[0].as_ref().map(|h| (h, idle[0])),
                Part::WingR => hoses[1].as_ref().map(|h| (h, idle[1])),
                _ => None,
            };
            let own = &mut turns[b.part as usize];
            own.1 = last;
            for (t, m) in own.0.iter_mut().zip(&bones[..=last]) {
                *t = view * m.matrix3;
            }
            if let Some((h, idle)) = hose {
                // Towards the shoulder it is bent: there its triangles know best which way it looks.
                let hand = view * f.body.matrix3 * Mat3A::from(h.hand());
                (own.0[0], own.0[1], own.1) = (hand, hand * idle, 1);
            }
            let lift = lifted(b.part, self.lies);
            // The beak opens first, and only then its flesh swings.
            let undo = hinge.matrix3.transpose();
            let verts = &mut self.verts[first..first + b.mesh.pos.len()];
            first += verts.len();
            let fingers = soft.on(b.part);
            b.loosen(verts, pose, &swing, &fingers, undo);
            let axes = |m: Affine3A| [m.matrix3.x_axis, m.matrix3.y_axis, m.matrix3.z_axis, m.translation].map(four);
            let bones = bones.map(|m| axes(stage * m));
            if limb && hose.is_none() && soft.draws(b.part) {
                // Some of its corners, and where they would be seen if no fingers drew at it.
                still.extend((first - verts.len()..first).zip(verts.iter()).filter(|(_, v)| free(b.part, v.rest) >= 1.0).step_by(verts.len() / 40 + 1).map(|(i, v)| {
                    let own = f32x4::from(v.pos) - four(fingers.give(Vec3::from_slice(&v.rest)).into());
                    let (m, p) = (bones[last], own.to_array());
                    (b.part, i, cam.project(m[0] * splat(p[0]) + m[1] * splat(p[1]) + m[2] * splat(p[2]) + m[3])[..3].try_into().unwrap_or_default())
                }));
            }
            for (v, h) in verts.iter_mut().zip(along) {
                let p = if let Some((hose, _)) = hose {
                    four(tilt.transform_point3a(hose.bend(Vec3::from_slice(&v.pos)).into()))
                } else {
                    let m = between(&bones, h * last as f32);
                    m[0] * splat(v.pos[0]) + m[1] * splat(v.pos[1]) + m[2] * splat(v.pos[2]) + m[3]
                };
                v.pos = cam.project(p);
                v.pos[2] += lift;
                v.nrm = [0.0; 4];
            }
            let side = from_side(self.near[0]);
            if side > 0.0 {
                for (v, r) in verts.iter_mut().zip(&b.root) {
                    // (And its tip points up a little.)
                    let tip = (v.rest[2] - 0.66).max(0.0) * 4.0;
                    v.pos[1] -= tip * tip * 0.025 * side * cam.unit;
                    v.pos[2] += r * side;
                }
            }
        }
        // A neck that is pushed together is a flat shelf that we see edge on: there a breath decides whether the skin faces us,
        // and the line under the chin would come in pieces. So the chin comes down over it, and hides it from side to side.
        self.tucked = f.tucked();
        if self.tucked > 0.0 {
            let tips = (f.turn * Vec3::X).y;
            for i in &self.throat {
                let v = &mut self.verts[*i as usize];
                let over = self.tucked * smooth(0.82, 0.88, v.rest[1]) * smooth(1.08, 0.94, v.rest[1]) * smooth(0.0, 0.2, v.rest[2]);
                // (Further where its head tips up.)
                let up = tips * v.rest[0];
                v.pos[1] += (0.035 + 0.5 * (up + (up * up + 1e-4).sqrt())) * over * cam.unit;
                v.pos[2] += 0.07 * over;
            }
        }
        lean(&mut self.verts, &self.idx, &mut self.front);
        // The body leans after what fingers draw at, and the feet stay where they are. One that no fingers hold and that shows us its
        // sole, for the duck sits, stays before the belly.
        let stirred = soft.stirred();
        let soles = [Part::FootL, Part::FootR].map(|foot| match f.limb(pose, foot) {
            Some(m) if stirred > 0.0 && !soft.draws(foot) => (foot, stirred * smooth(0.0, 0.3, -(stage.matrix3 * m.matrix3 * Vec3A::Y).z)),
            _ => (foot, 0.0),
        });
        for (foot, _) in soles.into_iter().filter(|s| s.1 > 0.0) {
            let from: usize = self.parts[..foot as usize].iter().map(|b| b.mesh.pos.len()).sum();
            let n = self.parts[foot as usize].mesh.pos.len();
            let own = self.verts.iter().enumerate().skip(from).take(n).filter(|(_, v)| free(foot, v.rest) >= 1.0);
            still.extend(own.step_by(n / 40 + 1).map(|(i, v)| (foot, i, [v.pos[0], v.pos[1], f32::MAX])));
        }
        self.over = self.across(&still);
        for (foot, sole) in soles.into_iter().filter(|s| s.1 > 0.0) {
            self.over[foot as usize - Part::WingL as usize] *= sole;
        }
        for (part, over) in LIMBS.into_iter().zip(self.over).filter(|o| o.1 > 0.0) {
            let from: usize = self.parts[..part as usize].iter().map(|b| b.mesh.pos.len()).sum();
            self.verts[from..][..self.parts[part as usize].mesh.pos.len()].iter_mut().for_each(|v| v.pos[2] += over * free(part, v.rest));
        }
        // The belly hangs over the legs: its line lies before them (see `outline`), and also before the leg of a foot that is lifted or
        // kicked out. So from the ankle upwards that is further away from us than it is; everything at one place of the picture by the
        // same, or the lines behind it would shine through. (Not if one of its toes is up there as well.)
        for (i, foot) in [Part::FootL, Part::FootR].into_iter().enumerate() {
            let Step { bones, behind, before } = f.step(pose, i);
            let from: usize = self.parts[..foot as usize].iter().map(|b| b.mesh.pos.len()).sum();
            // (A leg that goes straight away from us goes into the belly: that must not cut off the round top of its foot.)
            for (v, h) in self.verts[from..].iter_mut().zip(&self.parts[foot as usize].head) {
                v.pos[2] += SHORT * before * (1.0 - h);
            }
            if behind == 0.0 {
                continue;
            }
            let [own, root] = bones.map(|b| stage * f.foot(i, b));
            let seen = |m: Affine3A, p: Vec3| {
                let p = cam.project(four(m.transform_point3a((p * Vec3::new([1.0, -1.0][i], 1.0, 1.0)).into())));
                Vec2::new(p[0], p[1]) / cam.unit
            };
            let (ankle, hock) = (seen(own, look::ANKLE), seen(root, HOCK));
            let up = (hock - ankle).normalize_or_zero();
            let high = TIPS.map(|p| (seen(own, p) - ankle).dot(up)).into_iter().fold(f32::MIN, f32::max);
            let back = 0.25 * behind * smooth(0.01, 0.03, hock.distance(ankle)) * smooth(0.02, -0.06, high);
            for v in &mut self.verts[from..][..self.parts[foot as usize].mesh.pos.len()] {
                v.pos[2] -= back * smooth(-0.03, 0.04, (Vec2::new(v.pos[0], v.pos[1]) / cam.unit - ankle).dot(up));
            }
        }
        let unit = f32x4::from([cam.unit, cam.unit, 1.0, 0.0]);
        let mut verts = self.verts.iter_mut();
        // Pressed flat, the top of its head lies open to the sky: what is meant for its edge would be a white patch there.
        let edge = smooth(0.42, 0.70, f.squash.y);
        for b in &self.parts {
            let (bones, last) = &turns[b.part as usize];
            let (bones, last) = (bones.map(|m| [m.x_axis, m.y_axis, m.z_axis].map(four)), *last);
            let along = b.along().0;
            let most = if b.part == Part::Tuft { edge } else { 1.0 };
            for ((fix, h), v) in b.fix.iter().zip(along).zip(&mut verts) {
                let m = between(&bones, h * last as f32);
                let n = f32x4::from(v.nrm) * unit;
                let l = (n * n).reduce_add().sqrt();
                let d = m[0] * splat(fix[0]) + m[1] * splat(fix[1]) + m[2] * splat(fix[2]);
                let mut n = (n + d * splat(l)).to_array();
                n[2] = if fix[3] > 0.0 { n[2].max(fix[3] * most * l) } else { n[2] + fix[3] * l };
                v.nrm = n;
            }
        }
        for (i, wing) in [Part::WingL, Part::WingR].into_iter().enumerate().filter(|w| hoses[w.0].is_some()) {
            self.comb(wing, 0.012 * cam.unit * self.reach[i].grip);
        }
        // Seen from the side the beak is one round piece where its two halves come out of the cheek.
        let side = from_side(self.near[0]);
        if side > 0.0 {
            let [skin, top, low] = [0, 1, 2].map(|i| self.parts[i].mesh.pos.len());
            for v in &mut self.verts[skin..skin + top + low] {
                let k = side * smooth(0.190, 0.090, look::before_root(Vec3::from_slice(&v.rest)));
                if k > 0.0 && v.nrm[2] > 0.0 {
                    let long = v.nrm[0].hypot(v.nrm[1]).hypot(v.nrm[2]);
                    let up = ((v.rest[1] - 1.070) / 0.120).clamp(-0.95, 0.95);
                    // (Turned a little away from the light, or its root would shine white.)
                    let out = (1.0 - up * up).sqrt() * long;
                    let round = [out * 0.42, up * long, out * 0.90];
                    (0..3).for_each(|i| v.nrm[i] += (round[i] - v.nrm[i]) * k);
                }
            }
        }
        // On top of the head the rim runs out towards the curl: as far to the side of it, always as much, or it would leave the
        // outline and look like the seam of a cap.
        let right = self.right;
        for i in &self.crown {
            let v = &mut self.verts[*i as usize];
            let aside = (v.rest[0] * right.x + v.rest[2] * right.z).abs();
            let lift = CROWN * edge * smooth(0.42, 0.14, aside);
            v.nrm[2] = v.nrm[2].max(lift * v.nrm[0].hypot(v.nrm[1]).hypot(v.nrm[2]));
        }
        // Where the head sinks onto the chest the fold between them melts in the middle: there both face the same way. What
        // is left of it are its two ends.
        let sunk = smooth(0.04, 0.12, f.sunk());
        if sunk > 0.0 {
            let mid = cam.at(f.root.transform_point3(f.head.transform_point3(look::NECK + Vec3::new(0.0, 0.16, 0.50)) * f.squash)).x;
            for i in &self.throat {
                let v = &mut self.verts[*i as usize];
                let k = sunk * 0.90 * throat(Vec3::from_slice(&v.rest)) * smooth(0.60, 0.28, (v.pos[0] - mid).abs() / cam.unit);
                if k > 0.0 && v.nrm[2] > 0.0 {
                    let long = v.nrm[0].hypot(v.nrm[1]).hypot(v.nrm[2]);
                    (v.nrm[1], v.nrm[2]) = (v.nrm[1] * (1.0 - k), v.nrm[2] + (long - v.nrm[2]) * k);
                }
            }
        }
        // A wing that lies on the body throws a soft shade on it. (Lifted off, it soon does not.)
        for i in 0..2 {
            let w = &pose.wing[i];
            let now = [f.beside(&Wing::default(), [1.0, -1.0][i]), self.lies[i] * smooth(0.40, 0.10, w.raise.abs().max(w.swing.abs()))];
            if now != self.cast[i] && (now[1] > 0.0 || self.cast[i][1] > 0.0) {
                for (k, ways) in &self.casts[i] {
                    let c = look::nook(self.parts[0].mesh.col[*k as usize], 1.0 - 0.40 * seen_from(ways, now));
                    self.verts[*k as usize].col[..3].copy_from_slice(&c.to_array());
                }
            }
            self.cast[i] = now;
        }
        // Where a raised wing grows out of its side the body goes over into it: its edge there would be a dark seam.
        for (arm, wing) in self.parts[0].arms.iter().zip(&pose.wing) {
            let up = smooth(0.4, 1.2, wing.raise);
            for &(i, close) in arm.iter().filter(|_| up > 0.0) {
                let n = &mut self.verts[i as usize].nrm;
                n[2] = n[2].max(n[0].hypot(n[1]) * 1.6 * up * close);
            }
        }
        // A wing that lies on the body comes out of it: its root faces the way that what is behind it does, and has its colour.
        let mut first: usize = self.parts[..Part::WingL as usize].iter().map(|b| b.mesh.pos.len()).sum();
        for (i, b) in self.parts[Part::WingL as usize..=Part::WingR as usize].iter().enumerate() {
            let over = drawn(self.over[i]);
            let up = self.lifts[i];
            let away = over.max(up);
            let on = self.lies[i].max(away).max(self.moves[i][0]);
            if on > 0.0 || self.worn[i] > 0.0 {
                let long = |v: f32x4| (v * v).reduce_add().sqrt().max(1e-9);
                // Four corners of the skin at a time: where they are seen, which way they face, their colour.
                // (Its own: not in the shade that the wing throws on it. Nor in that of the shoulder, if it has left that.)
                let bare = |k: usize| {
                    let own = self.parts[0].mesh.col[k];
                    if over > 0.0 { own.lerp(look::plumage(Vec3::from_slice(&self.verts[k].rest)), over) } else { own }
                };
                let seen: Vec<(&Vert, Vec3)> = self.flanks[i].iter().map(|k| *k as usize).filter(|k| on > 0.0 && self.verts[*k].nrm[2] > 0.0).map(|k| (&self.verts[k], bare(k))).collect();
                let behind: Vec<[[f32x4; 4]; 3]> = seen.chunks_exact(4).map(|v| {
                    let of = |f: &dyn Fn(&(&Vert, Vec3)) -> f32x4| f32x4::transpose([0, 1, 2, 3].map(|k| f(&v[k])));
                    [of(&|v| v.0.pos.into()), of(&|v| f32x4::from(v.0.nrm) / splat(long(v.0.nrm.into()))), of(&|v| four(v.1.into()))]
                }).collect();
                let hair = splat((0.03 * cam.unit).powi(2));
                for (k, down) in &b.grown {
                    let much = smooth(0.07 + 0.17 * up, -0.04 + 0.12 * up, *down);
                    let (v, own) = (&mut self.verts[first + *k as usize], four(b.mesh.col[*k as usize].into()));
                    let mut col = own;
                    if v.nrm[2] > 0.0 && !behind.is_empty() {
                        // The nearer, the more.
                        let (x, y, mut sum) = (splat(v.pos[0]), splat(v.pos[1]), [f32x4::ZERO; 7]);
                        for [p, n, c] in &behind {
                            let far = (x - p[0]) * (x - p[0]) + (y - p[1]) * (y - p[1]) + hair;
                            // (Away from its shoulder it takes after what faces us there, not after the rim of the body.)
                            let near = (f32x4::ONE + (n[2] * n[2] * n[2] - f32x4::ONE) * splat(away)) / (far * far);
                            for (s, v) in sum.iter_mut().zip([n[0], n[1], n[2], c[0], c[1], c[2], f32x4::ONE]) {
                                *s += v * near;
                            }
                        }
                        let [x, y, z, r, g, b, all] = sum.map(|s| s.reduce_add());
                        let (n, was, much) = (f32x4::from([x, y, z, 0.0]), f32x4::from(v.nrm), splat(much * on));
                        v.nrm = (was + (n * splat(long(was) / long(n)) - was) * much).to_array();
                        col += (f32x4::from([r, g, b, 0.0]) / splat(all) - own) * much;
                    }
                    v.col[..3].copy_from_slice(&col.to_array()[..3]);
                }
            }
            self.worn[i] = on;
            first += b.mesh.pos.len();
        }
        self.retreat(cam.unit * pose.size);
    }

    /// Wings and feet that fingers draw over the body: how much nearer to us than it is each of them has to be drawn, so that it
    /// goes in front of the flesh, and not into it. `still`: some of their corners, and where these would be seen without the
    /// fingers. What is in the flesh there already, the root of a limb, may be as deep in it as that.
    fn across(&self, still: &[(Part, usize, [f32; 3])]) -> [f32; 4] {
        let mut over = [0.0f32; 4];
        if still.is_empty() {
            return over;
        }
        let mut spots: Vec<([f32; 3], f32)> = still.iter().flat_map(|(_, i, was)| [Vec3::from_slice(&self.verts[*i].pos).to_array(), *was]).map(|p| (p, 0.0)).collect();
        let ends = [0, 1].map(|k| spots.iter().fold([f32::MAX, f32::MIN], |e, (p, _)| [e[0].min(p[k]), e[1].max(p[k])]));
        let skin = self.parts[Part::Skin as usize].mesh.idx.chunks_exact(3).zip(&self.front).filter(|t| *t.1);
        for (t, _) in skin {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| self.verts[i as usize].pos);
            if [0, 1].iter().any(|&k| a[k].max(b[k]).max(c[k]) < ends[k][0] || a[k].min(b[k]).min(c[k]) > ends[k][1]) {
                continue;
            }
            for (p, deep) in &mut spots {
                if let Some(near) = near_at([&a, &b, &c], p) {
                    *deep = deep.max(near + BEFORE - p[2]);
                }
            }
        }
        for ((part, ..), deep) in still.iter().zip(spots.chunks_exact(2)) {
            let own = &mut over[*part as usize - Part::WingL as usize];
            *own = own.max(deep[0].1 - deep[1].1);
        }
        // (A foot stays behind what the wings hold there: its toes would come through that.)
        let bare = 1.0 - self.reach.iter().fold(0.0f32, |g, r| g.max(r.grip));
        over[2..].iter_mut().for_each(|o| *o *= bare);
        over
    }

    /// A wing that moves before the body goes in front of the flesh, and not into it: while the duck is drawn, the skin behind it
    /// draws back. From where we look that is not to be seen; and what is before the wing stays there, be it a thing that it
    /// holds or a beak that combs it. `unit`: pixels.
    fn retreat(&mut self, unit: f32) {
        self.depths.clear();
        let skin = self.parts[Part::Skin as usize].mesh.pos.len();
        for (wing, [trunk, head]) in [Part::WingL, Part::WingR].into_iter().zip(self.moves).filter(|w| w.1[0] > 0.0) {
            let from: usize = self.parts[..wing as usize].iter().map(|b| b.mesh.pos.len()).sum();
            let n = self.parts[wing as usize].mesh.pos.len();
            // Some of its corners, and how much they are out of its side: its root stays in there.
            let own = self.verts[from..][..n].iter().step_by(n / 160 + 1);
            let spots: Vec<[f32; 4]> = own.map(|v| [v.pos[0], v.pos[1], v.pos[2] - BEFORE, smooth(0.04, 0.14, look::down_wing(Vec3::from_slice(&v.rest)))]).filter(|s| s[3] > 0.0).collect();
            let near = 0.11 * unit;
            let ends = [0, 1].map(|k| spots.iter().fold([f32::MAX, f32::MIN], |e, s| [e[0].min(s[k] - near), e[1].max(s[k] + near)]));
            for (i, v) in (0..).zip(&self.verts[..skin]) {
                if v.nrm[2] <= 0.0 || [0, 1].iter().any(|&k| v.pos[k] < ends[k][0] || v.pos[k] > ends[k][1]) {
                    continue;
                }
                let much = trunk + (head - trunk) * smooth(look::NECK.y - 0.06, look::NECK.y + 0.06, v.rest[1]);
                let by = spots.iter().fold(0.0f32, |by, s| {
                    let far = ((v.pos[0] - s[0]).powi(2) + (v.pos[1] - s[1]).powi(2)) / (near * near);
                    by.max((v.pos[2] - s[2]) * s[3] * ((1.0 - far) * 1.4).clamp(0.0, 1.0))
                }) * much;
                if by > 0.0 {
                    self.depths.push((i, v.pos[2] - by));
                }
            }
        }
        // (Behind both wings it draws back as far as it has to for either.)
        self.depths.sort_by_key(|d| d.0);
        self.depths.dedup_by(|b, a| {
            let same = a.0 == b.0;
            if same { a.1 = a.1.min(b.1) }
            same
        });
    }
    /// Seen from the front only the corners of the beak lie on the cheek, and its lower half on the chin, and by a little: they
    /// are as deep in it as their line is wide, and with every breath of a turn that would come and go in pieces. So they come
    /// a little nearer while they are drawn; but not where something lies on the beak already, like a cap or a wing. `unit`:
    /// pixels.
    fn pout(&mut self, unit: f32, pose: &Pose) {
        let skin = self.parts[Part::Skin as usize].mesh.pos.len();
        self.depths.truncate(self.depths.partition_point(|d| (d.0 as usize) < skin));
        let (smile, side) = (pose.face.smile, from_side(self.near[0]));
        // Sad, its upper corners hang below those of the lower half. From above and from beside it one would look in there over
        // them, and see a red speck on the cheek: so none of them comes out of it, and those of the lower half stay in there also
        // where the beak begins to come out for the side (see `rooting`), until its mouth is only a line there.
        let hang = smooth(0.0, -0.25, smile) * smooth(0.615, 0.755, self.above + 0.63 * self.near[0].abs() - 0.30 * smile);
        let home = hang * side * smooth(0.70, 0.55, side);
        // From below, or when fingers draw it out, one would see the cut at its root under the chin, straight as a board.
        let lowest = |own: &Vec<u32>| own.iter().map(|i| Vec2::from_slice(&self.verts[*i as usize].pos).dot(self.down)).fold(f32::MIN, f32::max);
        let cut = (lowest(&self.chin[0]) - lowest(&self.chin[1])) / unit;
        self.pout = (1.0 - hang) * (1.0 - smooth(0.018, 0.045, cut));
        let most = 0.09 * pose.size * (1.0 - side);
        if most <= 0.0 {
            return;
        }
        let near = 0.11 * unit;
        let room = [near, near, most + 0.01];
        let [lo, hi] = self.lips.iter().fold([[f32::MAX; 3], [f32::MIN; 3]], |[lo, hi], (i, ..)| {
            let p = &self.verts[*i as usize].pos;
            [[0, 1, 2].map(|k| lo[k].min(p[k] - room[k])), [0, 1, 2].map(|k| hi[k].max(p[k] + room[k]))]
        });
        let beak: usize = self.parts[..=Part::BeakLow as usize].iter().map(|b| b.mesh.pos.len()).sum();
        let before: Vec<[f32; 4]> = self.verts[beak..].iter().map(|v| v.pos).filter(|p| (0..3).all(|k| p[k] > lo[k] && p[k] < hi[k])).collect();
        self.depths.extend(self.lips.iter().map(|(i, much, red)| {
            let p = self.verts[*i as usize].pos;
            // (What comes near has its say by and by, from the side as from behind: or the corners would jump.)
            let by = before.iter().fold(most, |by, o| {
                let (x, y, z) = (o[0] - p[0], o[1] - p[1], o[2] - p[2]);
                let aside = (x * x + y * y) / (near * near);
                by.min((z - 0.01).max(-1.5 * z).max(0.0) + most * (1.5 * aside - 0.45).max(0.0))
            });
            (*i, p[2] + by * much * self.pout - home * red)
        }));
    }
    /// The corners in `depths` go to the depth where they are drawn, or back to where they are.
    fn swap(&mut self) {
        self.depths.iter_mut().for_each(|(i, z)| std::mem::swap(z, &mut self.verts[*i as usize].pos[2]));
    }

    /// Takes the props added since `bend` out again. For things that fade: drawn into a picture of their own first.
    pub fn strip(&mut self) {
        self.verts.truncate(self.duck.0);
        self.idx.truncate(self.duck.1);
        self.mats.truncate(self.duck.1 / 3);
        self.paints.clear();
        self.stamps.clear();
        self.close.truncate(self.duck.0);
    }
    /// A wing that holds something is bent, and seen from anywhere: there the corners along its rim stand in little steps, and
    /// its line looks like the edge of torn paper. So each of them goes to the middle between its neighbours on both sides.
    /// (By `most` pixels.)
    fn comb(&mut self, wing: Part, most: f32) {
        let own = |s: &&[u16; 4]| self.mats[s[2] as usize] & !FAINT == wing as u8 && self.front[s[2] as usize] != self.front[s[3] as usize];
        let edge: Vec<[usize; 2]> = self.sides[..self.under].iter().filter(own).map(|s| [s[0], s[1]].map(usize::from)).collect();
        let first = self.parts[..wing as usize].iter().map(|b| b.mesh.pos.len()).sum::<usize>();
        for _ in 0..2 {
            let mut near = vec![(Vec2::ZERO, 0); self.parts[wing as usize].mesh.pos.len()];
            for [a, b] in edge.iter().flat_map(|[a, b]| [[a, b], [b, a]]) {
                let n = &mut near[a - first];
                *n = (n.0 + Vec2::from_slice(&self.verts[*b].pos), n.1 + 1);
            }
            for (v, (sum, n)) in self.verts[first..].iter_mut().zip(near).filter(|v| v.1.1 == 2) {
                let way = (sum / n as f32 - Vec2::from_slice(&v.pos)) * 0.5;
                let way = way.clamp_length_max(most);
                (v.pos[0], v.pos[1]) = (v.pos[0] + way.x, v.pos[1] + way.y);
            }
        }
    }

    /// The next picture has another size and is drawn from scratch: mostly it is another scene. Gives back the room that the
    /// things of the last one have taken.
    pub fn trim(&mut self) {
        self.strip();
        self.verts.shrink_to_fit();
        self.idx.shrink_to_fit();
        self.mats.shrink_to_fit();
        self.close.shrink_to_fit();
        // (The rims count on the width of the picture.)
        (self.last.spots, self.moved, self.rims) = Default::default();
    }
    /// Spots all over its skin and its wings, as they are bent now, on the stage: for what is wound round the duck.
    pub fn spots(&self, cam: &Cam, f: &mut dyn FnMut(Vec3)) {
        let mut k = 0;
        for b in &self.parts {
            let own = &self.verts[k..k + b.mesh.pos.len()];
            if matches!(b.part, Part::Skin | Part::WingL | Part::WingR) {
                own.iter().step_by(3).for_each(|v| f(cam.place(Vec2::new(v.pos[0], v.pos[1]), v.pos[2])));
            }
            k += own.len();
        }
    }

    /// All corners of a piece as they are bent now, on the stage: for what is laid over it (see `spots`).
    pub fn now<'a>(&'a self, part: Part, cam: &'a Cam) -> impl Iterator<Item = Vec3> + 'a {
        let from: usize = self.parts[..part as usize].iter().map(|b| b.mesh.pos.len()).sum();
        self.verts[from..][..self.flesh(part).pos.len()].iter().map(|v| cam.place(Vec2::new(v.pos[0], v.pos[1]), v.pos[2]))
    }

    /// The curl comes out of the top of what it wears on its head: so much further up, after `bend`. Its foot stays under that.
    pub(crate) fn sprouts(&mut self, by: Vec3, cam: &Cam) {
        let from: usize = self.parts[..Part::Tuft as usize].iter().map(|b| b.mesh.pos.len()).sum();
        for (v, rest) in self.verts[from..].iter_mut().zip(&self.parts[Part::Tuft as usize].mesh.pos) {
            let up = smooth(look::CURL[3].0.y, look::CURL[4].0.y, rest.y);
            v.pos = cam.see(cam.place(Vec2::new(v.pos[0], v.pos[1]), v.pos[2]) + by * up);
        }
    }

    /// The line of the picture up to which its curl reaches, as it is bent now. (`Hook::Tuft` is what is highest at rest.)
    pub fn peak(&self) -> f32 {
        let from: usize = self.parts[..Part::Tuft as usize].iter().map(|b| b.mesh.pos.len()).sum();
        self.verts[from..][..self.flesh(Part::Tuft).pos.len()].iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min)
    }

    /// Puts a prop into the same picture as the duck, after `bend`. `place`: from the prop's axes to the stage.
    /// At most 200 props at a time; its triangles hide and are hidden like everything else.
    pub fn add(&mut self, m: &Mesh, place: &Affine3A, paint: Paint, cam: &Cam) {
        let base = self.verts.len() as u32;
        // Squashed or stretched, a surface faces another way than its spots move.
        let turn = Mat3::from_rotation_x(cam.tilt) * Mat3::from(place.matrix3).inverse().transpose();
        room_for(&mut self.verts, m.pos.len());
        room_for(&mut self.idx, m.idx.len());
        for i in 0..m.pos.len() {
            let n = (turn * m.nrm[i]).normalize_or_zero();
            let (p, c) = (m.pos[i], m.col[i]);
            let uv = m.uv.get(i).copied().unwrap_or_default();
            self.verts.push(Vert { pos: cam.see(place.transform_point3(p)), nrm: [n.x, n.y, n.z, 0.0], col: [c.x, c.y, c.z, 0.0], rest: [uv.x, uv.y, 0.0, 0.0] });
        }
        self.close.resize(self.verts.len(), 1.0);
        self.idx.extend(m.idx.iter().map(|i| i + base));
        self.mats.extend(std::iter::repeat_n(PROPS + self.paints.len() as u8, m.idx.len() / 3));
        self.stamps.push((stamp(m, &paint), base as usize));
        self.paints.push(paint);
    }

    /// Lays a piece of the duck somewhere else for this picture: after `bend`. `m`: its corners there (in the order of
    /// `flesh`), and where they face; `place`: from those axes to the stage. For its shade see `relight`.
    pub fn lay(&mut self, part: Part, m: &Mesh, place: &Affine3A, cam: &Cam) {
        let from: usize = self.parts[..part as usize].iter().map(|b| b.mesh.pos.len()).sum();
        let turn = Mat3::from_rotation_x(cam.tilt) * Mat3::from(place.matrix3);
        for (v, (p, n)) in self.verts[from..].iter_mut().zip(m.pos.iter().zip(&m.nrm)) {
            let n = turn * *n;
            (v.pos, v.nrm) = (cam.see(place.transform_point3(*p)), [n.x, n.y, n.z, 0.0]);
        }
        // Others of its triangles face us now.
        let (from, n) = (self.parts[..part as usize].iter().map(|b| b.mesh.idx.len() / 3).sum::<usize>(), self.flesh(part).idx.len() / 3);
        for (t, front) in self.idx[from * 3..].chunks_exact(3).zip(&mut self.front[from..]).take(n) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec2::from_slice(&self.verts[i as usize].pos));
            *front = (b - a).perp_dot(c - a) < 0.0;
        }
    }

    /// Draws the duck (if `duck`) and the props added since, over what is there.
    pub fn draw(&mut self, r: &mut Raster, out: &mut [[u8; 4]], pose: &Pose, duck: bool, unit: f32) {
        self.pout(unit * pose.size, pose);
        self.stirred(pose, duck, unit);
        self.swap();
        let bare = self.trace(duck, unit * pose.size, pose.size);
        self.paint(r, out, pose, duck, unit, None);
        self.wipe(bare);
    }

    /// The same when `out` still holds what was drawn there last, by this rig with this raster: only what has changed
    /// since is wiped and drawn again. `under`: what lies below it all, as large as `out`, or empty for nothing.
    /// Gives the part of the picture that is new: left, top, right, bottom (all 0: none).
    pub fn renew(&mut self, r: &mut Raster, out: &mut [[u8; 4]], under: &[[u8; 4]], pose: &Pose, duck: bool, unit: f32) -> [usize; 4] {
        self.pout(unit * pose.size, pose);
        let known = self.stirred(pose, duck, unit);
        self.swap();
        let bare = self.trace(duck, unit * pose.size, pose.size);
        if !known {
            if under.is_empty() { out.fill([0; 4]) } else { out.copy_from_slice(under) }
        }
        let part = self.paint(r, out, pose, duck, unit, known.then_some(Kept { moved: &self.moved, under }));
        self.wipe(bare);
        part
    }

    /// Adds the outline: a narrow ribbon along every side where a piece of the duck turns away from us. It leans away from
    /// us, so whatever lies right behind the piece covers its outer half, and at the end of a fold it runs out to a point.
    /// Gives how many corners and triangles there were before.
    fn trace(&mut self, duck: bool, unit: f32, size: f32) -> (usize, usize) {
        let bare = (self.verts.len(), self.mats.len());
        if !duck {
            return bare;
        }
        // Under a quilt only a part of the duck is drawn.
        let mut there = vec![];
        if let Some(seen) = &self.seen {
            there.resize(self.front.len(), false);
            seen.iter().for_each(|t| there[*t as usize] = true);
        }
        // Sides that are hardly seen, or that we look along, would only make tiny pieces: their ends become one. (A duck that
        // is drawn smaller than it is keeps as many of them: a whole row of short ones would shrink to a point, and with it
        // the line around its curl.)
        let short = 1.4 * size.min(1.0);
        self.rim.clear();
        self.ends.resize(bare.0, 0);
        self.away.resize(bare.0, Vec3::ZERO);
        let mut edge = std::mem::take(&mut self.edge);
        edge.clear();
        edge.extend(self.sides[..self.under].iter().filter(|s| self.front[s[2] as usize] != self.front[s[3] as usize]));
        edge.extend(self.brink.iter().filter(|s| self.front[s[2] as usize]).map(|s| [s[0], s[1], s[2], s[2]]));
        for &[a, b, t, o] in &edge {
            let (t, o) = (t as usize, o as usize);
            if !there.is_empty() && !there[if self.front[t] { t } else { o }] {
                continue;
            }
            // The way round that has the duck on its left.
            let (a, b, t) = if self.front[t] { (a, b, t) } else { (b, a, o) };
            let [p, q] = [a, b].map(|i| self.verts[i as usize].pos);
            if (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) < short * short {
                self.weld(a, b, short);
            }
            self.rim.push([a, b, self.mats[t] as u16]);
        }
        self.edge = edge;
        let (turn, us) = (self.frame.turn, self.frame.us);
        // (Bent down to the ground with its neck stretched out it has its head before its back, however little that is turned itself.)
        let bent = self.frame.crane.length() > 0.10 && self.frame.neck.matrix3.y_axis.y < 0.955;
        if self.pulled || self.tucked > 0.0 || bent || turn.x.hypot(turn.z) > 0.10 || us.z < -0.05 {
            self.fold();
        }
        let flat = self.tail(unit);
        let stands = |i: u16| flat.iter().find(|f| f.0 == i).map_or(1.0, |f| f.1);
        // Where it begins and ends it is nothing yet.
        for i in 0..self.rim.len() {
            let [a, b, part] = self.rim[i];
            let (a, b) = (self.stand(a), self.stand(b));
            let faint = if matches!(part as u8 & !FAINT, SKIN | TUFT) { part as u8 & FAINT } else { 0 };
            if a == b {
                continue;
            }
            // Away from the piece, right and up.
            let [p, q] = [a, b].map(|i| &self.verts[i as usize]);
            let out = Vec3::new(p.pos[1] - q.pos[1], p.pos[0] - q.pos[0], Vec3::from_slice(&p.rest).distance(Vec3::from_slice(&q.rest)) * unit);
            for i in [a, b] {
                let (ends, away) = (&mut self.ends[i as usize], &mut self.away[i as usize]);
                *ends = *ends + 1 | faint;
                *away += out;
            }
        }
        let wide = light::pen(unit);
        let (lamp, night) = (self.lamp.as_deref().map(|l| &l[0]), self.night());
        let ink = Ink { lamp, night, side: from_side(self.near[0]), pout: self.pout, lies: self.lies, moves: self.moves.map(|m| m[0]), over: [0, 1].map(|i| drawn(self.over[i])), hangs: self.hangs, lifts: self.lifts, backs: self.backs, tucked: self.tucked, grips: self.reach.each_ref().map(|r| r.grip), trunk: self.trunk, lines: light::LINE.map(|l| l.map(|c| {
            let c = hex(c);
            let c = f32x4::from([c.x, c.y, c.z, 0.0]);
            if lamp.is_some() { c } else { screen(c * night) }
        })) };
        room_for(&mut self.verts, self.rim.len() * 3);
        room_for(&mut self.idx, self.rim.len() * 9);
        for i in 0..self.rim.len() {
            let [a, b, part] = self.rim[i];
            let (a, b) = (self.stand(a), self.stand(b));
            // (Between two feathers: there the lines of `look::quills` are. And what the chin hangs over is not to be seen.)
            let hidden = |i: u16| { let [_, y, z, _] = self.verts[i as usize].rest; self.tucked > 0.0 && y < 0.86 && z > 0.0 || stands(i) <= 0.0 };
            if a == b || part & FAINT as u16 != 0 && (!matches!(part as u8 & !FAINT, SKIN | TUFT) || hidden(a) && hidden(b)) {
                continue;
            }
            let [p, q] = [a, b].map(|i| {
                let post = &mut self.posts[i as usize];
                if *post == 0 {
                    *post = self.verts.len() as u32;
                    self.lined.extend([[i, i]; 2]);
                    let ends = self.ends[i as usize];
                    let v = &self.verts[i as usize];
                    // (Around the foot of the curl one line goes on where the other ends.)
                    let on = v.rest[1] > 1.7 && matches!(part as u8 & !FAINT, SKIN | TUFT);
                    let wide = if ends & !FAINT < 2 && !on { 0.0 } else { wide * stands(i) };
                    let two = outline(v, part as u8 & !FAINT, wide, ends & FAINT != 0, self.away[i as usize], &ink);
                    self.verts.extend(two);
                }
                *post
            });
            // Its outer rim is a bow, though the side is straight.
            match bow([a, b].map(|i| &self.verts[i as usize]), [p, q].map(|i| &self.verts[i as usize + 1])) {
                Some(v) => {
                    let m = self.verts.len() as u32;
                    self.lined.push([a, b]);
                    self.verts.push(v);
                    self.idx.extend([p, p + 1, m, p, m, q, q, m, q + 1]);
                }
                None => self.idx.extend([p, p + 1, q + 1, p, q + 1, q]),
            }
        }
        for [a, b, _] in self.rim.drain(..) {
            for i in [a, b] {
                (self.roots[i as usize], self.ends[i as usize], self.away[i as usize]) = (i, 0, Vec3::ZERO);
            }
        }
        self.mats.resize(self.idx.len() / 3, LINE);
        self.gentle.resize(bare.1, false);
        self.gentle.resize(self.mats.len(), true);
        // It moves with its corner.
        if !self.moved.is_empty() {
            self.moved.truncate(bare.0);
            for [a, b] in &self.lined {
                let m = self.moved[*a as usize].max(self.moved[*b as usize]);
                self.moved.push(m);
            }
        }
        for [i, _] in self.lined.drain(..) {
            self.posts[i as usize] = 0;
        }
        bare
    }
    /// Where flesh lies on flesh, at the chin, where a finger pulls or where the tail stands before the back, the line runs
    /// out, and so it does at the foot of the curl where the head goes on behind it; and a wing has none between its own
    /// feathers. Finds those sides of the outline.
    fn fold(&mut self) {
        let (mut inner, mut rim) = (std::mem::take(&mut self.inner), std::mem::take(&mut self.lines));
        for part in [Part::Skin, Part::Tuft, Part::WingL, Part::WingR].map(|p| p as u16) {
            let (tuft, wing) = (part == Part::Tuft as u16, part == Part::WingL as u16 || part == Part::WingR as u16);
            // (The curl lies on the head and on itself.)
            let ground = |s: u16| s == part || tuft && s == SKIN as u16;
            let own = |s: &&[u16; 3]| s[2] == part && (!tuft || self.verts[s[0] as usize].rest[1] < WILT.y + 0.03);
            let at = |i: u16| { let p = self.verts[i as usize].pos; [p[1], p[0]] };
            // How far it reaches in each row of pixels, and in each column.
            let front = |t: u16| self.front[t as usize];
            let hidden = self.sides[self.under..].iter().filter(|s| ground(self.mats[s[2] as usize] as u16) && front(s[2]) != front(s[3]));
            let hidden = hidden.map(|s| if front(s[2]) { [s[0], s[1]] } else { [s[1], s[0]] });
            let open = self.open.iter().filter(|s| tuft && front(s[2])).map(|s| [s[0], s[1]]);
            let hidden = hidden.chain(open);
            rim.clear();
            rim.extend(self.rim.iter().filter(|s| ground(s[2] & !(FAINT as u16))).map(|s| [s[0], s[1]]).chain(hidden).map(|s| s.map(at)));
            let size = rim.iter().flatten().fold([0.0f32; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
            for (r, n) in self.spread.iter_mut().zip(size) {
                r.clear();
                r.resize(n.min(8000.0) as usize + 1, [f32::MAX, f32::MIN]);
            }
            for [p, q] in &rim {
                for (k, reach) in self.spread.iter_mut().enumerate() {
                    let (p, q) = if p[k] < q[k] { (p, q) } else { (q, p) };
                    let slope = (q[1 - k] - p[1 - k]) / (q[k] - p[k]).max(1e-3);
                    for i in p[k].max(0.0).ceil() as usize..(q[k].floor() + 1.0).max(0.0) as usize {
                        let (r, x) = (&mut reach[i], p[1 - k] + slope * (i as f32 - p[k]));
                        *r = [r[0].min(x), r[1].max(x)];
                    }
                }
            }
            // A spot a little outside of a side. If it lies between the outermost lines, both to the sides and up and down,
            // the piece may go on there; or it is a bay, as between back and tail. (Where the curl ends on the head it is
            // looked at closely: no stub may stick into the head.)
            let spread = &self.spread;
            let [off, room] = if tuft { [0.50, 0.0] } else { [2.5, 1.5] };
            inner.extend(self.rim.iter().enumerate().filter(|(_, s)| own(s)).filter_map(|(i, s)| {
                let [a, b] = [s[0], s[1]].map(|i| &self.verts[i as usize]);
                // (Down and right. At the root of a wing a corner may look anywhere, see `outline`.)
                let out = if wing { Vec2::new(b.pos[0] - a.pos[0], a.pos[1] - b.pos[1]) } else { Vec2::new(-a.nrm[1] - b.nrm[1], a.nrm[0] + b.nrm[0]) };
                let out = out.normalize_or_zero() * off;
                let p = [(a.pos[1] + b.pos[1]) * 0.5 + out.x, (a.pos[0] + b.pos[0]) * 0.5 + out.y];
                let within = |k: usize| spread[k].get(p[k].max(0.0) as usize).is_some_and(|r| r[0] + room < p[1 - k] && p[1 - k] < r[1] - room);
                (within(0) && within(1)).then_some((i as u32, p))
            }));
            // The outline goes round the piece: from a spot on it, one more line to the right goes up than down.
            inner.retain(|(_, [y, x])| rim.iter().map(|[p, q]| {
                let (a, b) = (p[0] > *y, q[0] > *y);
                let right = (q[1] - p[1]) * (y - p[0]) - (x - p[1]) * (q[0] - p[0]);
                (a & !b & (right <= 0.0)) as i32 - (!a & b & (right >= 0.0)) as i32
            }).sum::<i32>() != 0);
            for (i, _) in inner.drain(..) {
                self.rim[i as usize][2] |= FAINT as u16;
            }
        }
        (self.inner, self.lines) = (inner, rim);
    }
    /// How wide the line between tail and back is at its corners (0 to 1): it runs out as the fold does. Where the two are
    /// nearly one it would go on in steps, from corner to corner.
    fn tail(&self, unit: f32) -> Vec<(u16, f32)> {
        let mut line: Vec<(u16, f32)> = vec![];
        for i in self.rim.iter().filter(|s| s[2] == (SKIN | FAINT) as u16).flat_map(|s| [s[0], s[1]]).map(|i| self.stand(i)) {
            if self.verts[i as usize].rest[2] < BEHIND && !line.iter().any(|l| l.0 == i) {
                line.push((i, 1.0));
            }
        }
        // Just outside of the tail: how much further away is the back there?
        let beside = |i: u16| {
            let v = &self.verts[i as usize];
            let out = Vec2::new(v.nrm[0], -v.nrm[1]).normalize_or_zero() * 0.012 * unit;
            [v.pos[0] + out.x, v.pos[1] + out.y, 0.0]
        };
        let within = line.iter().fold([[f32::MAX; 2], [f32::MIN; 2]], |[lo, hi], l| {
            let p = beside(l.0);
            [[lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]]
        });
        let back = self.rump.iter().map(|t| *t as usize).filter(|t| !line.is_empty() && self.front[*t]);
        let back = back.map(|t| [0, 1, 2].map(|k| &self.verts[self.idx[t * 3 + k] as usize].pos));
        let back: Vec<_> = back.filter(|t| (0..2).all(|k| t.iter().any(|p| p[k] > within[0][k]) && t.iter().any(|p| p[k] < within[1][k]))).collect();
        for (i, wide) in &mut line {
            let (v, p) = (&self.verts[*i as usize], beside(*i));
            let there = back.iter().filter_map(|t| near_at(*t, &p)).fold(f32::MIN, f32::max);
            // (Before the desktop it is an outline like any other.)
            if there > f32::MIN {
                *wide = smooth(0.10, 0.20, v.pos[2] - there) * smooth(0.22, 0.13, Vec3::from_slice(&v.rest).distance(look::DRAKE[4].0));
            }
        }
        line
    }
    /// Which corner stands for this one in the outline.
    fn stand(&self, mut i: u16) -> u16 {
        while self.roots[i as usize] != i {
            i = self.roots[i as usize];
        }
        i
    }
    /// From now on one of them stands for both, if they are no further apart than this.
    fn weld(&mut self, a: u16, b: u16, short: f32) {
        let (a, b) = (self.stand(a), self.stand(b));
        let [p, q] = [a, b].map(|i| self.verts[i as usize].pos);
        if a != b && (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) < short * short {
            self.roots[b as usize] = a;
        }
    }
    fn wipe(&mut self, (corners, triangles): (usize, usize)) {
        self.verts.truncate(corners);
        self.idx.truncate(triangles * 3);
        self.mats.truncate(triangles);
        self.swap();
    }

    /// Finds out how far each corner has moved since the last picture. What is painted anew counts as if it had moved.
    /// False: that picture is of no use, all is different.
    fn stirred(&mut self, pose: &Pose, duck: bool, unit: f32) -> bool {
        if self.lamp.is_none() && self.last.lamp.is_some() {
            self.dim(&[]);
        }
        // (How much nearer than it is a corner is drawn, the fourth number of its place says.)
        for (i, z) in &self.depths {
            let p = &mut self.verts[*i as usize].pos;
            p[3] = z - p[2];
        }
        let mut known = self.last.spots.len() == self.verts.len() && self.alike(&self.last, duck);
        self.gentle.clear();
        self.gentle.extend(self.zones.iter().map(|z| z & SHARP == 0).chain(self.calm.iter().copied()));
        // The blush is a mere breath of colour. Eyes and brows have edges: there every pixel is asked for.
        let slack = (1.5 / unit - 0.02).max(0.0);
        let idx = &self.parts[Part::Skin as usize].mesh.idx;
        for (i, own) in self.facial.iter().enumerate() {
            let [eye, brow] = self.sight.places(i).map(|b| b.map_or([1.0, -1.0, 1.0, -1.0], |[l, r, d, u]| [l - slack, r + slack, d - slack, u + slack]));
            for (c, at) in own.corners.iter().zip(&own.spots) {
                self.beyond[*c as usize] = beside(*at, eye) | beside(*at, brow) << 4;
            }
            for t in &own.triangles {
                let k = &idx[*t as usize * 3..][..3];
                let same = self.beyond[k[0] as usize] & self.beyond[k[1] as usize] & self.beyond[k[2] as usize];
                self.gentle[*t as usize] &= same & 0xF != 0 && same & 0xF0 != 0;
            }
        }
        if unit > 140.0 {
            // Drawn large, the feet have a shine that is finer than their triangles.
            let feet = self.mats.partition_point(|m| *m < Part::FootL as u8)..self.mats.partition_point(|m| *m <= Part::FootR as u8);
            self.gentle[feet].fill(false);
        }
        self.gentle.resize(self.duck.1 / 3, false);
        self.gentle.extend(self.mats[self.duck.1 / 3..].iter().map(|m| self.paints[(*m - PROPS) as usize].gentle));
        (self.stride, self.twitch) = (None, 0.0);
        let (l, f) = (&self.last, &pose.face);
        if known {
            let night = (self.daylight - l.daylight).abs() * HUE;
            self.moved.resize(self.verts.len(), 0.0);
            let mut most = f32x4::ZERO;
            for (((now, was), near), out) in self.verts.chunks(4).zip(l.spots.chunks(4)).zip(self.close.chunks(4)).zip(self.moved.chunks_mut(4)) {
                // The last ones may be fewer than four: then one is asked for more than once.
                let i: [usize; 4] = std::array::from_fn(|i| i.min(out.len() - 1));
                let [x, y, z, by] = f32x4::transpose(i.map(|i| f32x4::from(now[i].pos) - f32x4::from(was[i])));
                let z = z * f32x4::splat(unit) * f32x4::from(i.map(|i| near[i]));
                let m = (x * x + y * y + z * z).sqrt();
                most = most.fast_max(m);
                // (When only that changes nothing has moved, but it has to be drawn anew.)
                out.iter_mut().zip((m + by.abs() * f32x4::splat(unit) + f32x4::splat(night)).to_array()).for_each(|(o, m)| *o = m);
            }
            let far = most.to_array().into_iter().fold(0.0, f32::max);
            self.stride = Some(far);
            // After a leap nobody knows what was where.
            known = far < 48.0;
        }
        if known {
            let by = self.painted(l, f, unit);
            self.twitch = by.iter().fold(0.0, |a, b| a.max(*b));
            if by.iter().any(|m| *m > 0.0) {
                let idx = &self.parts[Part::Skin as usize].mesh.idx;
                for t in self.facial.iter().flat_map(|f| &f.triangles).map(|t| *t as usize) {
                    let what = self.zones[t] & !SHARP;
                    if what != 0 {
                        let most = (0..by.len()).filter(|b| what >> b & 1 != 0).fold(0.0f32, |m, b| m.max(by[b]));
                        idx[t * 3..][..3].iter().for_each(|i| self.moved[*i as usize] = self.moved[*i as usize].max(most));
                    }
                }
            }
            let (skin, lips) = (self.parts[0].mesh.pos.len(), self.parts[1].mesh.pos.len() + self.parts[2].mesh.pos.len());
            // The inside of the beak is painted too.
            let open = ((pose.beak - l.beak).abs() + (f.tongue - l.face.tongue).abs() + (f.wry - l.face.wry).abs() + (f.purse - l.face.purse).abs()) * HUE;
            self.moved[skin..skin + lips].iter_mut().for_each(|m| *m += open);
            let pale = (self.pale - l.pale).abs() * HUE;
            if pale > 0.0 {
                let mut first = 0;
                for b in &self.parts {
                    b.dull.iter().for_each(|(i, _)| self.moved[first + *i as usize] += pale);
                    first += b.mesh.pos.len();
                }
            }
            if self.pits != l.pits {
                let mut first = 0;
                for b in &self.parts {
                    let own = first..first + b.mesh.pos.len();
                    first = own.end;
                    if matches!(b.part, Part::Skin | Part::Tuft) {
                        for (v, m) in self.verts[own.clone()].iter().zip(&mut self.moved[own]) {
                            *m += (hollowed(&self.pits, v.rest, b.part as u8) - hollowed(&l.pits, v.rest, b.part as u8)).abs() * HUE;
                        }
                    }
                }
            }
            for ((corners, now), was) in self.casts.iter().zip(&self.cast).zip(&l.cast).filter(|((_, a), b)| a != b && a[1].max(b[1]) > 0.0) {
                corners.iter().for_each(|(i, ways)| self.moved[*i as usize] += (seen_from(ways, *now) - seen_from(ways, *was)).abs() * HUE);
            }
            // (The root of a wing that comes away from its shoulder is painted anew.)
            let mut first: usize = self.parts[..Part::WingL as usize].iter().map(|b| b.mesh.pos.len()).sum();
            for (b, (now, was)) in self.parts[Part::WingL as usize..].iter().zip(self.loose().into_iter().zip(l.over)) {
                b.grown.iter().filter(|_| now != was).for_each(|(k, _)| self.moved[first + *k as usize] += (now - was).abs() * HUE);
                first += b.mesh.pos.len();
            }
            let red = (pose.flush - l.flush).abs() * HUE;
            if red > 0.0 {
                let mut first = 0;
                for b in &self.parts {
                    let own = first..first + b.mesh.pos.len();
                    first = own.end;
                    if matches!(b.part, Part::Skin | Part::WingL | Part::WingR) {
                        self.moved[own].iter_mut().for_each(|m| *m += red);
                    }
                }
            }
            for (i, (now, was)) in self.stamps.iter().zip(&l.stamps).enumerate() {
                if now != was {
                    let end = self.stamps.get(i + 1).map_or(self.moved.len(), |s| s.1);
                    self.moved[now.1..end].iter_mut().for_each(|m| *m += HUE);
                }
            }
        }
        let mut l = std::mem::take(&mut self.last);
        self.note(&mut l, 1, pose, duck);
        self.last = l;
        known
    }

    /// Writes down what there is now, and where: one corner in `every`.
    fn note(&self, l: &mut Shown, every: usize, pose: &Pose, duck: bool) {
        l.spots.clear();
        l.spots.extend(self.verts.iter().step_by(every).map(|v| v.pos));
        l.stamps.clone_from(&self.stamps);
        l.pits.clone_from(&self.pits);
        (l.triangles, l.shades, l.duck, l.sight) = (self.idx.len(), self.shades, duck, self.sight);
        (l.face, l.flush, l.beak, l.daylight) = (pose.face, pose.flush, pose.beak, self.daylight);
        (l.lamp, l.seen, l.near, l.pale) = (self.lamp.clone(), self.seen.clone(), self.near, self.pale);
        (l.cast, l.over) = (self.cast, self.loose());
    }
    /// How much each wing has come away from its side, drawn by fingers or by itself.
    fn loose(&self) -> [f32; 2] {
        [0, 1].map(|i| drawn(self.over[i]).max(self.lifts[i]))
    }
    /// How far (pixels) what is painted on the skin has moved since that picture (see `twitch`).
    fn painted(&self, was: &Shown, f: &Face, unit: f32) -> [f32; 7] {
        let glow = |f: &Face, pale: f32| f.blush * (1.0 - BLANCH * pale);
        let mut by = twitch(&self.sight, &was.sight, (glow(f, self.pale) - glow(&was.face, was.pale)).abs(), unit);
        for i in 0..2 {
            // It has slid as well.
            let way = (self.near[i] - was.near[i]).abs() * 0.5 * unit;
            (by[i], by[2 + i], by[5 + i]) = (by[i] + way, by[2 + i] + way, by[5 + i] + way);
            by[4] += way * 0.5;
        }
        by
    }
    /// The same things as in that picture, in the same light?
    fn alike(&self, was: &Shown, duck: bool) -> bool {
        was.triangles == self.idx.len() && was.stamps.len() == self.stamps.len() && was.duck == duck
            && was.shades == self.shades && one(&self.lamp, &was.lamp) && one(&self.seen, &was.seen)
    }

    /// What there is now, for `far`: after `bend` and all props.
    pub fn mark(&self, pose: &Pose, duck: bool) -> Shown {
        let mut l = Shown::default();
        self.note(&mut l, SOME, pose, duck);
        l
    }
    /// How far (pixels) what there is now is from what was there at a `mark`, as long as that is less than `most`. A change
    /// of colour counts as if it had moved. None: farther, or other things.
    pub fn far(&self, was: &Shown, pose: &Pose, duck: bool, unit: f32, most: f32) -> Option<f32> {
        if !self.alike(was, duck) || was.stamps != self.stamps {
            return None;
        }
        let (f, g) = (&pose.face, &was.face);
        let hue = (self.daylight - was.daylight).abs() + (pose.flush - was.flush).abs() + (pose.beak - was.beak).abs() + (f.tongue - g.tongue).abs() + (f.wry - g.wry).abs() + (f.purse - g.purse).abs() + (self.pale - was.pale).abs();
        let pits = if self.pits == was.pits { 0.0 } else { self.pits.iter().chain(&was.pits).map(|p| p.much.abs()).fold(0.0, f32::max) };
        let over = was.over.iter().zip(self.loose()).map(|(was, now)| (now - was).abs()).fold(0.0, f32::max);
        let paint = self.painted(was, f, unit).into_iter().fold((hue + pits + over) * HUE, f32::max);
        let left = most - paint;
        let mut far = 0.0f32;
        for ((v, near), was) in self.verts.iter().zip(&self.close).step_by(SOME).zip(&was.spots) {
            let d: [f32; 3] = std::array::from_fn(|i| v.pos[i] - was[i]);
            far = far.max(d[0] * d[0] + d[1] * d[1] + (d[2] * unit * near).powi(2));
            if left <= 0.0 || far >= left * left {
                return None;
            }
        }
        Some(paint + far.sqrt())
    }

    fn paint(&self, r: &mut Raster, out: &mut [[u8; 4]], pose: &Pose, duck: bool, unit: f32, kept: Option<Kept>) -> [usize; 4] {
        let px = 1.0 / unit;
        let f = &pose.face;
        let balls = self.lamp.as_deref().unwrap_or(&self.balls);
        let plume = if self.lamp.is_some() { &balls[0] } else { &self.plume };
        let (skip, skip_t) = if duck { (0, 0) } else { (self.duck.1, self.duck.1 / 3) };
        let k = &self.colours;
        let four = |c: Vec3| f32x4::from([c.x, c.y, c.z, 0.0]);
        let (blush, hot) = (four(k.blush), four(hex(0xE93A28)));
        let flush = look::BLUSH[2] * f.blush * (1.0 - BLANCH * self.pale);
        let night = self.night();
        let seen = |light: f32x4, glow: f32| encode4(light * night + f32x4::splat(glow));
        // For each side: from a spot of the skin to its places on the cheek (in sizes of the blush) and beside the eye.
        let sides: [[f32x4; 4]; 2] = std::array::from_fn(|i| {
            let (c, e) = (&self.cheeks[i], &self.eyes[i]);
            let row = [(c.t / look::BLUSH[0], c.c), (c.b / look::BLUSH[1], c.c), (e.t, e.c), (e.b, e.c)];
            [row.map(|r| r.0.x), row.map(|r| r.0.y), row.map(|r| r.0.z), row.map(|r| -r.0.dot(r.1))].map(f32x4::from)
        });
        // Under a quilt only a part of the duck is drawn.
        let (mut some, mut of, mut calm) = (Vec::new(), Vec::new(), Vec::new());
        let (idx, mats, gentle) = match &self.seen {
            Some(t) if duck => {
                some.extend(t.iter().flat_map(|&t| &self.idx[t as usize * 3..][..3]).chain(&self.idx[self.duck.1..]).copied());
                of.extend(t.iter().map(|&t| &self.mats[t as usize]).chain(&self.mats[self.duck.1 / 3..]).copied());
                calm.extend(t.iter().copied().chain(self.duck.1 as u32 / 3..self.mats.len() as u32).map(|t| self.gentle.get(t as usize) == Some(&true)));
                (&some[..], &of[..], &calm[..])
            }
            _ => (&self.idx[skip..], &self.mats[skip_t..], &self.gentle[skip_t..]),
        };
        let dim = f32x4::from(DIM);
        let side = from_side(self.near[0]);
        // Of each picture that is laid over a prop, the copy that fits.
        let copy: Vec<usize> = self.paints.iter().map(|q| q.skin.as_ref().map_or(0, |t| t.copy(unit))).collect();
        // What is painted at a spot, before any light falls on it.
        let look = |s: &Spot| {
            let mut col = f32x4::from(s.col) * (f32x4::ONE - dim * f32x4::splat(s.col[3]));
            // Paint that lies on top like a sticker: eyes, brows, the inside of the beak. No lamp makes it pale, wherever
            // the head turns.
            let mut dab = (Vec3::ZERO, 0.0);
            let (mut baked, mut pink) = (false, 0.0);
            let p = s.rest;
            let (ball, glow) = if s.mat == Part::Skin as u8 {
                if pose.flush > 0.0 {
                    col += (hot - col) * f32x4::splat(flushed(p[1], pose.flush));
                }
                if p[1] > look::NECK.y - 0.12 && p[2] > ASIDE {
                    let i = (p[0] < 0.0) as usize;
                    let m = &sides[i];
                    let [a, b, u, v] = (m[0] * f32x4::splat(p[0]) + m[1] * f32x4::splat(p[1]) + m[2] * f32x4::splat(p[2]) + m[3]).to_array();
                    let d = a * a + b * b;
                    if side > 0.0 {
                        // The beak throws a soft shade on the cheek that it comes out of.
                        let near = smooth(-0.080, 0.0, look::before_root(Vec3::new(p[0], p[1], p[2]))) * smooth(0.140, 0.060, (p[1] - 1.078).abs());
                        col *= four(Vec3::ONE.lerp(Vec3::new(0.98, 0.72, 0.52), near * side));
                    }
                    if d < 4.0 {
                        pink = (fade(d * 1.4) * flush).min(1.0);
                        col += (blush - col) * f32x4::splat(pink);
                    }
                    if u.abs() < REACH[0] && v.abs() < REACH[1] {
                        dab = self.sight.at(i, u, v, k);
                    }
                }
                (plume, 0.0)
            } else if s.mat >= PROPS {
                let k = (s.mat - PROPS) as usize;
                let q = &self.paints[k];
                let mut glow = q.glow;
                if let Some(t) = &q.skin {
                    let own = t.at(copy[k], p[0], p[1]);
                    col *= f32x4::from(own);
                    glow *= own[3];
                    baked = q.baked;
                }
                (&balls[q.gloss as usize], glow)
            } else if s.mat == Part::WingL as u8 || s.mat == Part::WingR as u8 {
                col *= four(look::quills(Vec3::new(p[0].abs(), p[1], p[2]), px));
                if pose.flush > 0.0 {
                    // At its root as red as the body there, and more towards its tip: up beside a red head it would look bare.
                    let own = 0.45 * smooth(0.0, 0.4, pose.flush) * smooth(0.02, 0.26, look::down_wing(Vec3::new(p[0], p[1], p[2])));
                    col += (hot - col) * f32x4::splat(flushed(p[1], pose.flush).max(own));
                }
                (plume, 0.0)
            } else if matches!(s.mat, 1 | 2 | 5 | 6) {
                if s.mat >= Part::FootL as u8 {
                    dab = (k.furrow, look::furrows(Vec3::new(p[0].abs(), p[1], p[2]), px));
                } else {
                    if side > 0.0 {
                        // From the side it is as bright as from the front, and clean where both halves meet at its root.
                        let near = smooth(0.170, 0.060, look::before_root(Vec3::new(p[0], p[1], p[2])));
                        let own = hex(0xFC933A).lerp(hex(0xEC7A2A), smooth(1.060, 1.010, p[1]));
                        col += (four(own) - col) * f32x4::splat(near * side);
                        col *= four(Vec3::ONE.lerp(Vec3::new(1.02, 1.24, 1.40), side));
                    }
                    dab = look::beak_paint(look::on_beak(Vec3::new(p[0], p[1], p[2])), s.mat == Part::BeakLow as u8, pose, px, k);
                    if side > 0.0 {
                        dab = look::beak_corner(Vec3::new(p[0], p[1], p[2]), dab, side, pose.beak, px, k);
                    }
                }
                (&balls[1], 0.0)
            } else {
                (plume, 0.0)
            };
            if !self.pits.is_empty() && matches!(s.mat, SKIN | TUFT) {
                // (Less of it on the blush: apricot on pink is the colour of a burn.)
                let lost = hollowed(&self.pits, p, s.mat) * (1.0 - PALM * pink);
                col *= four(look::nook(Vec3::ONE, 1.0 - lost));
            }
            Look { col, dab, ball, glow, baked }
        };
        r.line = duck.then_some(LINE);
        r.holes = [0; 4];
        for k in (0..self.paints.len()).filter(|k| self.paints[*k].gloss == Paint::HOLE.gloss) {
            let m = PROPS as usize + k;
            r.holes[m / 64] |= 1 << (m % 64);
        }
        r.draw(&self.verts, idx, mats, gentle, kept, out, &|s| {
            let looks = s.each_ref().map(look);
            let light = Ball::look(looks.each_ref().map(|l| l.ball), s.each_ref().map(|s| s.nrm));
            std::array::from_fn(|i| {
                let (l, light) = (&looks[i], light[i]);
                let lit = if l.baked { l.col } else { l.col * light + f32x4::splat(light.to_array()[3]) };
                let c = seen(lit, l.glow);
                if l.dab.1 > 0.0 { c + (seen(four(l.dab.0), 0.0) - c) * f32x4::splat(l.dab.1) } else { c }
            })
        })
    }

    /// Lights the duck and the props that are not baked in another way, for this picture only: after `bend`.
    /// `balls`: soft, satin, glossy, as painted by `Ball::paint`. `shade`: how much of the light is kept from each
    /// corner of the duck (0 to 1, the pieces one after the other as in `Part`); it may be shorter.
    pub fn relight(&mut self, balls: &Rc<[Ball; 3]>, shade: &[f32]) {
        self.lamp = Some(balls.clone());
        // Where from is not said: a hollow is only dark then.
        self.pits.iter_mut().for_each(|p| p.lit = Vec3::ZERO);
        self.dim(shade);
    }

    fn dim(&mut self, shade: &[f32]) {
        let (rest, mut changed) = (std::iter::repeat(&0.0), false);
        for (v, s) in self.verts[..self.duck.0].iter_mut().zip(shade.iter().chain(rest)) {
            changed |= v.col[3] != *s;
            v.col[3] = *s;
        }
        self.shades = self.shades.wrapping_add(changed as u32);
    }

    /// Draws only these triangles of the duck in this picture (the rest is under a quilt, say): after `bend`. Fingers
    /// still feel all of it. For the numbers see `flesh`: the pieces come one after the other as in `Part`.
    pub fn veil(&mut self, seen: &Rc<[u32]>) {
        self.seen = Some(seen.clone());
    }
    /// Is its skin drawn at all in this picture there where that dot is? Under a quilt it is not (see `veil`), and what lies on it would come
    /// through that. (For a border see `stick`.)
    pub fn shows(&self, d: &Dot) -> bool {
        let Some(seen) = self.seen.as_ref().filter(|_| self.border.is_none()) else { return true };
        let whole = self.whole.get_or_init(|| {
            let (mut out, mut whole) = (vec![true; self.duck.1 / 3], vec![true; self.duck.0]);
            seen.iter().for_each(|t| out[*t as usize] = false);
            for (_, k) in out.iter().zip(self.idx.chunks_exact(3)).filter(|t| *t.0) {
                k.iter().for_each(|i| whole[*i as usize] = false);
            }
            whole
        });
        d.of.iter().any(|i| whole[*i as usize])
    }
    /// How far that dot is on the side of the border that is seen (duck units; below 0 it is not: see `only`).
    pub fn out(&self, d: &Dot) -> f32 {
        self.border.as_ref().map_or(f32::MAX, |(cam, border)| border(self.stands(d, cam).0))
    }
    /// Draws nothing of the duck that is lower than `y` on the stage as it is bent now (it stands in a tub, say): after `bend`.
    /// What is put on it afterwards can ask for that height, and stay above it as well.
    pub fn above(&mut self, y: f32, cam: &Cam) {
        self.only(cam, Box::new(move |p| p.y - y));
        self.level = Some(y);
    }
    /// How high the water stands around it in this picture: what `above` has been told.
    pub fn level(&self) -> Option<f32> {
        self.level
    }
    /// The same for a border of any shape. Of a triangle that crosses it all is drawn: whatever hides the rest has to begin a little
    /// before it.
    pub fn only(&mut self, cam: &Cam, border: Far) {
        let far: Vec<f32> = self.verts[..self.duck.0].iter().map(|v| border(cam.place(Vec2::new(v.pos[0], v.pos[1]), v.pos[2]))).collect();
        self.border = Some((*cam, border));
        let was = self.last.seen.take();
        let mut before = was.iter().flat_map(|w| w.iter()).peekable();
        let seen: Vec<u32> = (0..).zip(self.idx[..self.duck.1].chunks_exact(3)).filter(|(t, k)| {
            // What was seen in the last picture stays until it is well behind the border: else a mere breath would change what there is
            // to draw, and each picture would have to be made anew.
            let least = if before.next_if(|b| **b == *t).is_some() { -SLACK } else { 0.0 };
            k.iter().any(|i| far[*i as usize] > least)
        }).map(|(t, _)| t).collect();
        self.last.seen = was;
        self.seen = self.last.seen.clone().filter(|w| w[..] == seen[..]).or_else(|| Some(seen.into()));
    }

    /// Puts something into the picture that lies on its skin (the lines somebody has drawn there, say; its corners are places of the
    /// stage): after `only`. Where a border keeps the skin from being drawn this is not drawn either, and it ends right on that.
    #[optimize(size)]
    pub fn stick(&mut self, mut m: Mesh, paint: Paint, cam: &Cam) {
        if let Some((own, border)) = &self.border {
            let far: Vec<f32> = m.pos.iter().map(|p| cam.see(*p)).map(|p| border(own.place(Vec2::new(p[0], p[1]), p[2]))).collect();
            // A corner beyond the border goes back to it, towards one of its neighbours on this side: the shortest way there. So there are always
            // as many corners and triangles as without a border: else every picture would have to be made anew while the duck only breathes.
            let mut back = vec![(0.0, 0); far.len()];
            for t in m.idx.chunks_exact_mut(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
                for (i, j) in [(a, b), (b, c), (c, a), (b, a), (c, b), (a, c)].into_iter().filter(|(i, j)| far[*i] <= 0.0 && far[*j] > 0.0) {
                    let steep = (far[j] - far[i]) / m.pos[i].distance(m.pos[j]).max(1e-6);
                    if steep > back[i].0 {
                        back[i] = (steep, j);
                    }
                }
                if far[a].max(far[b]).max(far[c]) <= 0.0 {
                    // (Between three times the same corner there is nothing.)
                    t.fill(t[0]);
                }
            }
            for (i, (_, j)) in back.into_iter().enumerate().filter(|b| b.1.0 > 0.0) {
                m.pos[i] = m.pos[i].lerp(m.pos[j], far[i] / (far[i] - far[j]));
            }
        }
        self.add(&m, &Affine3A::IDENTITY, paint, cam);
    }

    /// What of it is bent out over the rim of something that it sits in (a belly that fingers draw over the brim of a tub, say) lies on
    /// that, and does not hang down before it; and its feet stay inside: after `bend`, and before `only`. `rim`, for a piece of it at a
    /// place of the stage: how high it is held there, where in the rim all goes that is much lower, how much of that counts there (0:
    /// nothing); and how near to us it may be: what is nearer is seen where it is, but behind whatever stands further out than that.
    #[optimize(size)]
    pub fn rests(&mut self, cam: &Cam, rim: &dyn Fn(Part, Vec3) -> (f32, Vec3, f32, f32)) {
        let (mut from, mut any, mut hides) = (0, false, false);
        for b in &self.parts {
            let own = from..from + b.mesh.pos.len();
            from = own.end;
            let foot = matches!(b.part, Part::FootL | Part::FootR);
            for v in &mut self.verts[own] {
                let p = cam.place(Vec2::new(v.pos[0], v.pos[1]), v.pos[2]);
                let (high, edge, much, near) = rim(b.part, p);
                let behind = p.z > near;
                if behind {
                    hides = true;
                    v.pos[2] = cam.see(p.with_z(near))[2];
                }
                let deep = high - p.y;
                if deep <= 0.0 || much <= 0.0 {
                    continue;
                }
                any = true;
                if foot {
                    v.pos = cam.see(p.lerp((edge * 0.8).with_y(p.y), much));
                    continue;
                }
                // It gives a little, and the less the further it is. What is lower goes round below, and back into the rim: so its line is
                // round there, and nobody sees where it ends.
                let sags = (high - edge.y).max(0.01);
                let gives = (-deep / sags).exp();
                let (down, back) = (1.0 - gives, (1.0 - gives) * (1.0 - gives));
                let to = Vec3::new(p.x, high, p.z).lerp(edge, back).with_y(high + (edge.y - high) * down);
                let at = cam.see(p.lerp(to, much));
                v.pos = [at[0], at[1], if behind { at[2].min(v.pos[2]) } else { at[2] }, at[3]];
                // (Down there it faces the ground.)
                let [x, y, z, _] = v.nrm;
                let (out, long) = (Vec2::new(p.x - edge.x, p.z - edge.z), x.hypot(y).hypot(z));
                let turns = Vec3::new(x * gives, y * (1.0 - back) - out.dot(Vec2::new(x, z)) * 2.0 * down * gives / sags, z * gives);
                let n = Vec3::new(x, y, z).lerp(turns.normalize_or(-Vec3::Y) * long, much).normalize_or(-Vec3::Y) * long;
                v.nrm = [n.x, n.y, n.z, 0.0];
            }
        }
        if hides {
            // (Skin that draws back behind a wing has a depth of its own.)
            for (i, z) in &mut self.depths {
                *z = z.min(self.verts[*i as usize].pos[2]);
            }
        }
        if any {
            // Others of its triangles face us now.
            for (t, front) in self.idx[..self.duck.1].chunks_exact(3).zip(&mut self.front) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec2::from_slice(&self.verts[i as usize].pos));
                *front = (b - a).perp_dot(c - a) < 0.0;
            }
        }
    }

    /// Where a hook is on the duck at rest.
    pub fn hook_rest(&self, h: Hook) -> Vec3 {
        self.hooks[h as usize].rest
    }

    /// A piece of the duck at rest.
    pub fn flesh(&self, part: Part) -> &Mesh {
        &self.parts[part as usize].mesh
    }

    /// What is under a pixel: the piece, the spot on it at rest, and its outward direction at rest.
    pub fn pick(&self, x: f32, y: f32) -> Option<(Region, Vec3, Vec3)> {
        self.picks([Vec2::new(x, y)])[0]
    }
    /// The same for some pixels that are close together.
    pub fn picks<const N: usize>(&self, at: [Vec2; N]) -> [Option<(Region, Vec3, Vec3)>; N] {
        self.hits(at).map(|b| {
            let (part, c, w) = b?;
            let m = self.flesh(part);
            let at = (0..3).map(|i| m.pos[c[i] as usize] * w[i]).sum::<Vec3>();
            let out = (0..3).map(|i| m.nrm[c[i] as usize] * w[i]).sum::<Vec3>().normalize_or_zero();
            Some((region(part, at), at, out))
        })
    }
    /// What is seen at a pixel, if that is its skin: for what is to stick there.
    pub fn dot(&self, px: Vec2) -> Option<Dot> {
        self.hits([px])[0].filter(|h| h.0 == Part::Skin).map(|(_, of, by)| Dot { of, by: by.into() })
    }
    /// Where that dot is as the skin is bent now, on the stage; and which way it faces.
    pub fn stands(&self, s: &Dot, cam: &Cam) -> (Vec3, Vec3) {
        let of = s.of.map(|i| &self.verts[i as usize]);
        let at = (0..3).map(|i| cam.place(Vec2::from_slice(&of[i].pos), of[i].pos[2]) * s.by[i]).sum();
        let out = (0..3).map(|i| Vec3::from_slice(&of[i].nrm) * s.by[i]).sum::<Vec3>();
        (at, (Mat3::from_rotation_x(-cam.tilt) * out).normalize_or(Vec3::Z))
    }
    /// Where that dot is on the duck at rest.
    pub fn lies(&self, s: &Dot) -> Vec3 {
        (0..3).map(|i| Vec3::from_slice(&self.verts[s.of[i] as usize].rest) * s.by[i]).sum()
    }
    /// The dot of one of its pieces that is nearest to a place, both at rest: for what sticks there without having been put there by a
    /// hand.
    pub fn near(&self, part: Part, rest: Vec3) -> Dot {
        let least = self.flesh(part).pos.iter().map(|p| p.distance(rest)).fold(f32::MAX, f32::min);
        self.near_in(&self.around(part, rest, least + BESIDE), rest)
    }
    /// All triangles of one of its pieces that come so near to a place, at rest: whoever looks for many dots there need not look at the
    /// whole duck for each.
    pub fn around(&self, part: Part, mid: Vec3, wide: f32) -> Around {
        let m = self.flesh(part);
        let near: Vec<bool> = m.pos.iter().map(|p| p.distance(mid) < wide).collect();
        let (mut corners, mut place) = (Vec::new(), vec![u32::MAX; near.len()]);
        let idx = m.idx.chunks_exact(3).filter(|t| t.iter().any(|i| near[*i as usize])).map(|t| [t[0], t[1], t[2]].map(|i| {
            let k = &mut place[i as usize];
            if *k == u32::MAX {
                *k = corners.len() as u32;
                corners.push(i);
            }
            *k
        })).collect();
        Around { part, mid, wide, corners, idx }
    }
    /// The same dot as `near` finds.
    pub fn near_in(&self, here: &Around, rest: Vec3) -> Dot {
        let from: usize = self.parts[..here.part as usize].iter().map(|b| b.mesh.pos.len()).sum();
        let m = self.flesh(here.part);
        let far: Vec<f32> = here.corners.iter().map(|i| m.pos[*i as usize].distance(rest)).collect();
        let corner = (0..far.len()).min_by(|a, b| far[*a].total_cmp(&far[*b])).unwrap_or(0);
        // It is on one of the triangles around there: not always on one of those that meet in the nearest corner.
        let most = far.get(corner).map_or(f32::MAX, |f| f + BESIDE);
        if rest.distance(here.mid) + most > here.wide {
            return self.near(here.part, rest);
        }
        let corner = here.corners[corner] as usize;
        let on = here.idx.iter().filter(|t| t.iter().any(|i| far[*i as usize] < most)).map(|t| {
            let t = t.map(|i| here.corners[i as usize]);
            let [a, b, c] = t.map(|i| m.pos[i as usize]);
            let (u, v, w) = (b - a, c - a, rest - a);
            let n = u.cross(v);
            let (y, z) = (w.cross(v).dot(n), u.cross(w).dot(n));
            let by = (Vec3::new(n.length_squared() - y - z, y, z)).max(Vec3::ZERO);
            let by = by / (by.x + by.y + by.z).max(1e-12);
            ((a * by.x + b * by.y + c * by.z).distance_squared(rest), Dot { of: t.map(|i| i + from as u32), by })
        });
        on.min_by(|a, b| a.0.total_cmp(&b.0)).map_or(Dot { of: [(corner + from) as u32; 3], by: Vec3::X }, |d| d.1)
    }
    /// The colour of the skin there.
    pub fn hue(&self, s: &Dot) -> Vec3 {
        (0..3).map(|i| Vec3::from_slice(&self.verts[s.of[i] as usize].col) * s.by[i]).sum()
    }
    /// The piece, the three corners of the triangle (among those of the piece), and how much of each, that are seen at these pixels.
    fn hits<const N: usize>(&self, at: [Vec2; N]) -> [Option<(Part, [u32; 3], [f32; 3])>; N] {
        // (Nothing has been drawn yet.)
        if self.verts.len() < self.duck.0 {
            return [None; N];
        }
        let (low, high) = at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let mut best = [None::<(f32, usize, [f32; 3])>; N];
        for (t, k) in self.idx[..self.duck.1].chunks_exact(3).enumerate() {
            let p = [self.verts[k[0] as usize].pos, self.verts[k[1] as usize].pos, self.verts[k[2] as usize].pos];
            let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
            let beside = |i: usize| p.iter().all(|p| p[i] < low[i]) || p.iter().all(|p| p[i] > high[i]);
            if area >= -1e-6 || beside(0) || beside(1) {
                continue;
            }
            for (at, best) in at.iter().zip(&mut best) {
                let e = |a: &[f32; 4], b: &[f32; 4]| ((b[0] - a[0]) * (at.y - a[1]) - (at.x - a[0]) * (b[1] - a[1])) / area;
                let w = [e(&p[1], &p[2]), e(&p[2], &p[0]), e(&p[0], &p[1])];
                if w[0] < 0.0 || w[1] < 0.0 || w[2] < 0.0 {
                    continue;
                }
                // (As it is drawn: one touches what one sees.)
                let near = |i: usize| self.depths.binary_search_by_key(&k[i], |d| d.0).map_or(p[i][2], |n| self.depths[n].1);
                let z = w[0] * near(0) + w[1] * near(1) + w[2] * near(2);
                if best.is_none_or(|b| z > b.0) {
                    *best = Some((z, t, w));
                }
            }
        }
        best.map(|b| {
            let (_, t, w) = b?;
            let mut k = t;
            let b = self.parts.iter().find(|b| {
                let n = b.mesh.idx.len() / 3;
                if k < n { true } else { k -= n; false }
            })?;
            Some((b.part, [0, 1, 2].map(|i| b.mesh.idx[k * 3 + i]), w))
        })
    }

    /// How a spot of the duck gets onto the stage: the piece it is on, what carries it there, and how far it swings by
    /// itself. It is at `way * (spot + swing + soft.on(piece).give(spot))`. `of`: what it belongs to, if that is known. A
    /// wing lies so close to the body that its spots could as well be on the skin behind it.
    pub fn way(&self, pose: &Pose, soft: &Soft, spot: Vec3, of: Option<Region>) -> (Part, Affine3A, Vec3) {
        let near = |b: &Bound| {
            let d = |i: usize| b.mesh.pos[i].distance_squared(spot);
            (0..b.mesh.pos.len()).map(|i| (d(i), i)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f32::MAX, 0))
        };
        let other = |b: &Bound| of.is_some_and(|r| region(b.part, spot) != r);
        let all = self.parts.iter().map(|b| (other(b), near(b), b));
        let (_, (_, i), b) = all.min_by(|a, b| a.0.cmp(&b.0).then(a.1 .0.total_cmp(&b.1 .0))).expect("a duck has parts");
        let f = Frame::of(pose, Some(soft));
        let m = f.bone(pose, b.part, b.head[i]);
        let full = if b.part == Part::Skin && pose.belly > 0.0 { b.mesh.nrm[i] * stuffed(pose.belly, spot) } else { Vec3::ZERO };
        // By itself it is where its own joint has turned it.
        let turned = hinge(b.part, pose, self.curl).transform_point3(spot) - spot;
        let (way, swing) = (f.root * Affine3A::from_scale(f.squash) * m, self.swing(pose, soft, &f).at(spot, &b.shares(i)) + full + turned);
        let hose = match b.part {
            Part::WingL => self.hose(0, pose, &f),
            Part::WingR => self.hose(1, pose, &f),
            _ => None,
        };
        let way = hose.map_or(way, |h| h.near(spot + swing + soft.on(b.part).give(spot)));
        (b.part, way, swing)
    }

    /// Where spots on the front of the trunk are on the stage in this moment, with all that makes them swell and swing: for
    /// what leans on them, before `bend`. Each spot with its outward direction at rest.
    pub fn front<'a>(&'a self, pose: &'a Pose, soft: &'a Soft, spots: &'a [(Vec3, Vec3)]) -> impl Iterator<Item = Vec3> + 'a {
        let f = Frame::of(pose, Some(soft));
        let (swing, fingers) = (self.swing(pose, soft, &f), soft.on(Part::Skin));
        spots.iter().map(move |&(rest, out)| {
            let mut at = rest + (rest * WIDER + RAISED) * (airy(rest) * pose.breath * 0.035);
            for k in [Node::Head, Node::Belly, Node::CheekL, Node::CheekR, Node::Butt].map(|n| n as usize) {
                at += swing.nodes[k] * share(k, rest);
            }
            at += out * (swallowed(pose.gulp, rest) + stuffed(pose.belly, rest)) + fingers.give(rest);
            f.root.transform_point3(f.nape(headward(rest)).transform_point3(at) * f.squash)
        })
    }

    pub fn counts(&self) -> (usize, usize) {
        (self.duck.0, self.duck.1 / 3)
    }
}

/// Places on the duck that things are fastened to: a bite in its beak, a rope in its wings, a cap on its head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Hook {
    /// Between the tips of the beak.
    Beak,
    /// Tips of the wings (L is on the right of the picture, as everywhere).
    WingL,
    WingR,
    /// Top of the head.
    Crown,
    /// Front of the neck.
    Chest,
    /// Middle of the back.
    Back,
    /// Under the feet.
    FootL,
    FootR,
    /// Middle of the face, between the eyes.
    Face,
    /// Highest spot of the curl on its head.
    Tuft,
}
const HOOKS: usize = 10;

#[derive(Clone, Copy, Default)]
struct Fastener {
    rest: Vec3,
    nodes: [f32; NODES],
    now: Affine3A,
}

impl Rig {
    /// Finds the places for `Hook` on the shapes, whatever they look like.
    fn fasteners(&self) -> [Fastener; HOOKS] {
        let best = |part: Part, score: &dyn Fn(Vec3) -> f32| {
            let b = &self.parts[part as usize];
            let i = (0..b.mesh.pos.len()).max_by(|&i, &j| score(b.mesh.pos[i]).total_cmp(&score(b.mesh.pos[j]))).unwrap_or(0);
            (b.mesh.pos[i], b.shares(i))
        };
        let mut o = [Fastener::default(); HOOKS];
        let mut set = |h: Hook, (rest, nodes): (Vec3, [f32; NODES])| o[h as usize] = Fastener { rest, nodes, now: Affine3A::from_translation(rest) };
        let (up, w) = best(Part::BeakTop, &|p| p.z - p.x.abs());
        let (low, _) = best(Part::BeakLow, &|p| p.z - p.x.abs());
        set(Hook::Beak, (Vec3::new(0.0, (up.y + low.y) * 0.5, up.z), w));
        set(Hook::WingL, best(Part::WingL, &|p| p.distance(look::SHOULDER)));
        set(Hook::WingR, best(Part::WingR, &|p| p.distance(mirror(look::SHOULDER))));
        let (p, w) = best(Part::Skin, &|p| p.y - p.x.abs() * 0.5 - p.z.abs() * 0.2);
        set(Hook::Crown, (Vec3::new(0.0, p.y, p.z), w));
        let (p, w) = best(Part::Skin, &|p| p.z - p.x.abs() * 0.5 - (p.y - look::NECK.y).abs() * 3.0);
        set(Hook::Chest, (Vec3::new(0.0, p.y, p.z), w));
        let (p, w) = best(Part::Skin, &|p| -p.z - p.x.abs() * 0.5 - (p.y - look::NECK.y + 0.2).abs() * 3.0);
        set(Hook::Back, (Vec3::new(0.0, p.y, p.z), w));
        set(Hook::FootL, best(Part::FootL, &|p| -p.y * 4.0 - (p.z - look::ANKLE.z - 0.1).abs()));
        set(Hook::FootR, best(Part::FootR, &|p| -p.y * 4.0 - (p.z - look::ANKLE.z - 0.1).abs()));
        let (p, w) = best(Part::Skin, &|p| p.z - p.x.abs() * 0.5 - (p.y - look::EYE[1]).abs() * 3.0);
        set(Hook::Face, (Vec3::new(0.0, p.y, p.z), w));
        set(Hook::Tuft, best(Part::Tuft, &|p| p.y));
        o
    }

    /// How a wing is made: from the shoulder to the tip, and where its flat outer side looks.
    fn arm(&self, part: Part) -> Arm {
        let (m, tip) = if part == Part::WingL { (1.0, Hook::WingL) } else { (-1.0, Hook::WingR) };
        let (root, tip) = (Vec3::new(look::SHOULDER.x * m, look::SHOULDER.y, look::SHOULDER.z), self.hooks[tip as usize].rest);
        let way = (tip - root).normalize();
        let thick = |d: Vec3| {
            let (a, b) = self.parts[part as usize].mesh.pos.iter().map(|p| p.dot(d)).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
            b - a
        };
        let side = way.any_orthonormal_vector();
        let out = (0..48).map(|i| Quat::from_axis_angle(way, i as f32 / 48.0 * std::f32::consts::PI) * side).min_by(|a, b| thick(*a).total_cmp(&thick(*b))).unwrap_or(side);
        Arm { root, tip, out: out * (out.x * m).signum() }
    }
    /// How far all soft parts are late. (A wing that holds something is where that is.)
    fn swing(&self, pose: &Pose, soft: &Soft, f: &Frame) -> Swing {
        let mut s = Swing::of(pose, soft, f);
        for (i, r) in self.reach.iter().enumerate() {
            s.nodes[Node::WingL as usize + i] *= (1.0 - r.grip.clamp(0.0, 1.0)).powi(2);
        }
        s
    }
    /// The way of a wing that reaches for something, from its shoulder in this moment.
    fn hose(&self, i: usize, pose: &Pose, f: &Frame) -> Option<Hose> {
        let joint = f.limb(pose, [Part::WingL, Part::WingR][i]).filter(|_| self.reach[i].grip > 0.0)?;
        let joint = Quat::from_mat3a(&(f.body.matrix3.inverse() * joint.matrix3));
        Some(Hose::new(&self.reach[i], self.arms[i], joint, f.root * Affine3A::from_scale(f.squash) * f.body))
    }

    /// Moves the hooks along with the duck; after `bend`, before props are added.
    pub fn pin(&mut self, pose: &Pose, soft: &Soft) {
        let f = self.frame;
        let swing = self.swing(pose, soft, &f);
        let hoses = [0, 1].map(|i| self.hose(i, pose, &f));
        for (k, h) in self.hooks.iter_mut().enumerate() {
            let part = [Part::BeakTop, Part::WingL, Part::WingR, Part::Skin, Part::Skin, Part::Skin, Part::FootL, Part::FootR, Part::Skin, Part::Tuft][k];
            // (The curl turns by itself.)
            let rest = if part == Part::Tuft { hinge(part, pose, self.curl).transform_point3(h.rest) } else { h.rest };
            let d = swing.at(h.rest, &h.nodes) + soft.on(part).give(h.rest);
            let up = [Hook::Beak, Hook::Crown, Hook::Face, Hook::Tuft].iter().any(|h| *h as usize == k);
            let m = f.limb(pose, part).unwrap_or(if up { f.head } else { f.body });
            let mut at = f.root.transform_point3(m.transform_point3(rest + d) * f.squash);
            if let Some(hose) = hoses.iter().enumerate().find_map(|(i, w)| w.as_ref().filter(|_| k == Hook::WingL as usize + i)) {
                at = hose.bend(rest + d);
            }
            // Things that are fastened turn along, but are not squashed.
            let axes = f.root.matrix3 * m.matrix3;
            h.now = Affine3A { matrix3: axes, translation: at.into() };
        }
    }

    /// From a hook's own axes (as the duck's at rest, origin at the hook) to the stage, for this moment.
    pub fn hook(&self, h: Hook) -> Affine3A {
        self.hooks[h as usize].now
    }
    /// The same for something soft that is pulled tight over it: it is pressed flat and drawn long together with the flesh.
    pub fn snug(&self, h: Hook) -> Affine3A {
        let (at, turn) = (self.hook(h), self.frame.root.matrix3);
        Affine3A { matrix3: turn * glam::Mat3A::from_diagonal(self.frame.squash) * turn.transpose() * at.matrix3, ..at }
    }
    /// The same for any spot beside its body, given as if it was at rest: for what leans against it.
    pub fn beside(&self, rest: Vec3) -> Affine3A {
        let f = self.frame;
        Affine3A { matrix3: f.root.matrix3 * f.body.matrix3, translation: f.root.transform_point3(f.body.transform_point3(rest) * f.squash).into() }
    }
    /// Where a hook is on the duck at rest: `Rig::place` tells where that is in any pose.
    pub fn rest(&self, h: Hook) -> Vec3 {
        self.hooks[h as usize].rest
    }
    /// Where the ball of a foot was drawn, in pixels of the last picture. 0: the foot on the right of the picture.
    pub fn sole(&self, i: usize) -> Vec2 {
        let part = Part::FootL as usize + i;
        let ball = look::NODES[Node::FootL as usize + i].0 * Vec3::new(1.0, 0.0, 1.0);
        let from = self.parts[..part].iter().map(|b| b.mesh.pos.len()).sum::<usize>();
        let corners = self.parts[part].mesh.pos.iter().zip(&self.verts[from..]);
        let near = corners.min_by(|a, b| a.0.distance_squared(ball).total_cmp(&b.0.distance_squared(ball)));
        near.map_or(Vec2::ZERO, |(_, v)| Vec2::new(v.pos[0], v.pos[1]))
    }

    /// The way of the whole duck in a pose: from its own axes to the stage. `trunk`: how much of what its trunk does by
    /// itself is in there, 0 to 1.
    pub fn root(pose: &Pose, trunk: f32) -> Affine3A {
        let f = Frame::of(pose, None);
        f.root * mix(Affine3A::IDENTITY, f.body, trunk)
    }
}

impl Default for Rig {
    fn default() -> Self {
        Self::new()
    }
}

/// Every side of these triangles, once: its corners as one triangle has them, that triangle, and the one beyond, which has
/// them the other way round.
fn sides(idx: &[u32], corners: usize) -> Vec<[u16; 4]> {
    // All that begin at the same corner stand together: where they lead, and in which triangle.
    let mut from = vec![0usize; corners + 1];
    idx.iter().for_each(|i| from[*i as usize + 1] += 1);
    (0..corners).for_each(|i| from[i + 1] += from[i]);
    let (mut next, mut to) = (from.clone(), vec![[0u16; 2]; idx.len()]);
    for (t, k) in idx.chunks_exact(3).enumerate() {
        for i in 0..3 {
            let n = &mut next[k[i] as usize];
            to[*n] = [k[(i + 1) % 3] as u16, t as u16];
            *n += 1;
        }
    }
    let of = |a: usize| &to[from[a]..from[a + 1]];
    let down = (0..corners).flat_map(|a| of(a).iter().filter(move |s| (s[0] as usize) < a).map(move |s| (a, s)));
    down.filter_map(|(a, [b, t])| of(*b as usize).iter().find(|s| s[0] as usize == a).map(|o| [a as u16, *b, *t, o[1]])).collect()
}

/// Is a spot so deep inside of another piece that it never comes out, however it is moved?
fn buried(part: Part, p: Vec3) -> bool {
    let p = Vec3::new(p.x.abs(), p.y, p.z);
    match part {
        // The hem of the curl lies over it, and covers its line as well.
        Part::Skin => false,
        Part::BeakTop | Part::BeakLow => look::skin(p) < -0.04,
        Part::WingL | Part::WingR => look::skin(p) < -0.02 && p.distance(look::SHOULDER) < 0.06,
        Part::FootL | Part::FootR => p.y > 0.20,
        // Further out the skin has its own again.
        Part::Tuft => look::skin(p) < 0.002 || p.y < look::CURL[3].0.y && p.x.hypot(p.z) > 0.135,
    }
}

/// A wing that lies on the body lies on it with its root as well: so much nearer than it is it is drawn, or a part of its
/// root would be hidden in the flesh. `lies`: see Rig.
fn lifted(part: Part, lies: [f32; 2]) -> f32 {
    0.20 * match part { Part::WingL => lies[0], Part::WingR => lies[1], _ => 0.0 }
}

/// How much a spot of a wing or a foot goes along when that is drawn in front of the body: a leg still comes out of the belly.
fn free(part: Part, rest: [f32; 4]) -> f32 {
    if matches!(part, Part::FootL | Part::FootR) { smooth(0.17, 0.10, rest[1]) } else { 1.0 }
}

/// What lies on the body is drawn well before it, for the outline of the belly lies in front of the belly (see `outline`).
const BEFORE: f32 = 0.12;

/// How much a wing is drawn over the body by fingers: there it lies on it, whichever way the duck is turned. `over`: see Rig.
fn drawn(over: f32) -> f32 {
    smooth(0.05, 0.25, over)
}

/// How near to us a triangle that faces us is at a spot of the picture. None: it is not there.
fn near_at([a, b, c]: [&[f32; 4]; 3], p: &[f32; 3]) -> Option<f32> {
    let beside = |a: &[f32; 4], b: &[f32; 4]| (b[1] - a[1]) * (p[0] - a[0]) - (b[0] - a[0]) * (p[1] - a[1]);
    let [u, v, w] = [beside(b, c), beside(c, a), beside(a, b)];
    (u >= 0.0 && v >= 0.0 && w >= 0.0 && u + v + w > 0.0).then(|| (u * a[2] + v * b[2] + w * c[2]) / (u + v + w))
}

/// How much we see its head from the side. `near`: see Rig.
fn from_side(near: f32) -> f32 {
    smooth(0.60, 0.85, near.abs()) * smooth(1.14, 1.02, near.abs())
}

/// From the side the cheek would cut the beak off like a board, for it bulges in front of the corners of the mouth. So there
/// the beak lies on the cheek, up to a bow (`look::before_root`, where it is cut: `fore`), and behind the bow it stays in the
/// cheek: so much nearer than it is a spot of it is drawn. (What lies behind each other comes as much nearer, and keeps its
/// order. The tip stays where it is: what it holds there has to stay before it.)
fn rooting(p: Vec3, fore: bool) -> f32 {
    if fore { 0.40 * smooth(0.72, 0.57, p.z) } else { -0.30 }
}

/// How red a spot of the skin at this height is after something hot: from the belly upwards ever redder, with no line where
/// it begins. `flush`: see Pose. (The first touch of it comes little by little.)
fn flushed(y: f32, flush: f32) -> f32 {
    let up = look::NECK.y - 0.10 + 1.45 * flush;
    0.74 * smooth(0.0, 0.05, flush) * smooth(up, up - 0.55, y) * smooth(look::NECK.y - 0.60, look::NECK.y + 0.42, y)
}

/// So much of the blush goes when all colour goes out of it.
const BLANCH: f32 = 0.9;

/// The outline is hardly to be seen there: only flesh that lies on flesh.
const FAINT: u8 = 128;

/// So much of red, green and blue is lost in the shade under a lamp.
const DIM: [f32; 4] = [0.72, 0.92, 1.0, 0.0];

/// The smallest cosine between the ways a triangle's corners face: 1 is flat.
fn flat(m: &Mesh, t: &[u32]) -> f32 {
    let n = [0, 1, 2].map(|k| m.nrm[t[k] as usize]);
    n[0].dot(n[1]).min(n[1].dot(n[2])).min(n[2].dot(n[0]))
}

/// Does a line between two feathers run over this triangle of a wing, or between two toes over one of a foot? `line`: is
/// there one at a spot?
fn lined(m: &Mesh, t: &[u32], line: impl Fn(Vec3) -> bool) -> bool {
    let p = [0, 1, 2].map(|k| half(m.pos[t[k] as usize]));
    let spots = [p[0], p[1], p[2], (p[0] + p[1]) * 0.5, (p[1] + p[2]) * 0.5, (p[2] + p[0]) * 0.5, (p[0] + p[1] + p[2]) / 3.0];
    spots.iter().any(|p| line(*p))
}

/// What the outline is drawn with in a picture. `lines`: see light::LINE; under a lamp as they are, else as the screen
/// shows them. `lies`: see Rig.
struct Ink<'a> {
    lamp: Option<&'a Ball>,
    night: f32x4,
    /// How much its head is seen from the side.
    side: f32,
    /// How much the corners of its beak come nearer, see Rig.
    pout: f32,
    lines: [[f32x4; 2]; 2],
    lies: [f32; 2],
    moves: [f32; 2],
    /// How much each wing is drawn over the body by fingers.
    over: [f32; 2],
    hangs: [f32; 2],
    lifts: [f32; 2],
    backs: [f32; 2],
    tucked: f32,
    /// How much each wing holds something.
    grips: [f32; 2],
    trunk: Oval,
}

/// The trunk as it is seen, about: its middle, and what makes a way from there (pixels right and down) a number that is 1
/// at its outline (squared).
#[derive(Clone, Copy, Default)]
struct Oval {
    mid: Vec2,
    form: [f32; 3],
}

impl Oval {
    /// Of an ellipsoid with these half axes.
    fn seen(cam: &Cam, stage: Affine3A, c: Vec3, r: Vec3) -> Self {
        let m = Mat3A::from_rotation_x(cam.tilt) * stage.matrix3 * Mat3A::from_diagonal(r * cam.unit);
        let [x, y] = [m.row(0), -m.row(1)];
        let (a, b, d) = (x.dot(x), x.dot(y), y.dot(y));
        let k = 1.0 / (a * d - b * b).max(1e-6);
        Oval { mid: cam.at(stage.transform_point3(c)), form: [d * k, -2.0 * b * k, a * k] }
    }
    fn far(&self, p: [f32; 4]) -> f32 {
        let (x, y) = (p[0] - self.mid.x, p[1] - self.mid.y);
        (self.form[0] * x + self.form[1] * y) * x + self.form[2] * y * y
    }
}

/// From light to what the raster wants for the corner of a line.
fn screen(c: f32x4) -> f32x4 {
    encode4(c) * f32x4::splat(255.0)
}

/// The outline at a corner of the duck: right on it, and further out. `part`: the piece it belongs to; `wide`: how wide a
/// line is (pixels); `faint`: see FAINT; `out`: away from the piece, to the right and up, as its side there says.
fn outline(v: &Vert, part: u8, wide: f32, faint: bool, out: Vec3, ink: &Ink) -> [Vert; 2] {
    let [x, y, z, _] = v.nrm;
    let l = (x * x + y * y).sqrt().max(1e-9);
    let (mut x, mut y) = (x / l, y / l);
    // Where the flesh is folded a corner may face us all the same: there is not much of a line.
    let mut steep = (2.0 * l / z.abs().max(1e-9)).min(1.0);
    let root = match part {
        3 | 4 => shoulder(Vec3::from_slice(&v.rest)),
        SKIN => ink.tucked * throat(Vec3::from_slice(&v.rest)),
        _ => 0.0,
    };
    if root > 0.3 {
        // Under a raised wing there is a crease where it grows out of the body: a corner there may look anywhere. So it may
        // under a chin that is drawn in, for there the shade is melted.
        let k = smooth(0.3, 0.6, root);
        [x, y] = Vec2::new(x, y).lerp(out.truncate().normalize_or_zero(), k).normalize_or_zero().to_array();
        steep += (1.0 - steep) * k;
    }
    let (lit, k) = light::line(x, y);
    let mut w = wide * k * steep;
    if part == Part::BeakTop as u8 {
        // It has none against its own ridge.
        w *= smooth(0.40, 0.0, y);
    }
    if matches!(part, 1 | 2) {
        // Nor on the cheek that it comes out of: there it is ever finer, the more its root turns to us.
        let turned = smooth(0.35, 0.75, z / l.hypot(z));
        let on = look::before_root(Vec3::from_slice(&v.rest));
        w *= 1.0 - ink.side.max(turned) * smooth(0.080, 0.020, on);
        // And what of it stays in the cheek has none there: it would shine through as a loose piece.
        w *= 1.0 - smooth(1.0, 0.5, ink.pout) * smooth(0.050, 0.020, on);
    }
    let horn = matches!(part, 1 | 2 | 5 | 6);
    let [a, b] = ink.lines[horn as usize];
    let mut c = a + (b - a) * f32x4::splat(lit);
    if !horn {
        // It takes after the plumage beside it: riper where that is apricot. (On the screen half as much is less than half.)
        let much = if ink.lamp.is_some() { 0.5 } else { 0.24 };
        c *= f32x4::ONE + (f32x4::from(v.col) * f32x4::from([1.0, 1.03, 1.09, 0.0]) - f32x4::ONE) * f32x4::splat(much);
    }
    if matches!(part, 5 | 6) {
        w *= 0.70;
    }
    // Flesh that is drawn out has a finer line.
    w *= 1.0 - 0.40 * smooth(1.15, 2.0, out.truncate().length() / out.z.max(1e-3));
    if part == SKIN {
        // Its side has none before a wing that hangs down there: when a cheek is pulled, a piece of it would come out like a
        // crack.
        let [x, y, z, _] = v.rest;
        let before = smooth(0.79, 0.74, y) * smooth(0.46, 0.54, y) * smooth(0.50, 0.57, x.abs()) * smooth(0.32, 0.18, (z - look::SHOULDER.z).abs());
        w *= 1.0 - before * ink.hangs[(x < 0.0) as usize];
        // Before one that feels about behind it, it begins at the shoulder, and quite fine.
        w *= 1.0 - ink.backs[(x < 0.0) as usize] * smooth(0.35, 0.45, x.abs()) * smooth(0.52, 0.70, y) * smooth(0.82, 0.72, y);
    }
    // A wing that lies on the body is a part of it: its line comes out of the plumage below the shoulder. From there on it
    // goes all the way round, as wide in the light as elsewhere, and as dark as against the desktop.
    let [lies, moves, over, lifts] = if matches!(part, 3 | 4) { [ink.lies, ink.moves, ink.over, ink.lifts].map(|k| k[part as usize - 3]) } else { [0.0; 4] };
    let on = lies.max(moves).max(over);
    if on > 0.0 {
        let inside = on * smooth(1.35, 1.05, ink.trunk.far(v.pos));
        // (Drawn over the body by fingers it comes away from its shoulder: there the line runs out further down, but for the
        // side that is seen against the desktop.)
        let further = 0.07 * over * smooth(0.3, -0.3, if part == 3 { x } else { -x });
        let gone = inside * smooth(further.max(0.215 * lifts) - 0.015, further.max(0.125 * lifts) - 0.065, look::down_wing(Vec3::from_slice(&v.rest)));
        w = (w + (wide * steep - w) * inside) * (1.0 - gone);
        // (Under a lamp all of this is still light, and not yet what the screen shows of it.)
        let plumage = f32x4::from(v.col);
        c += (if ink.lamp.is_some() { plumage } else { screen(plumage * ink.night) } - c) * f32x4::splat(gone * 0.6);
    }
    if let Some(ball) = ink.lamp {
        // (The light a little further in: at its very rim a ball is painted dark already.)
        let light = Ball::look([ball; 4], [[x, y, 0.8, 0.0]; 4])[0] * (f32x4::ONE - f32x4::from(DIM) * f32x4::splat(v.col[3]));
        c = screen(c * light * ink.night);
    }
    if faint {
        // The tail has its line down to where it goes over into the back.
        let gone = match part {
            SKIN if v.rest[2] < BEHIND => smooth(0.27, 0.43, Vec3::from_slice(&v.rest).distance(look::DRAKE[4].0)),
            // The belly on the ground lies in front of its own underside.
            SKIN if v.rest[1] < 0.35 => 1.0,
            TUFT => 1.0,
            _ => 0.6,
        };
        c += (screen(f32x4::from(v.col) * ink.night) - c) * f32x4::splat(gone * 0.6);
        w *= 1.0 - gone * gone;
    }
    let [r, g, b, _] = c.to_array();
    // How far behind the piece it begins, and ends: what lies closer behind it covers it, so it runs out softly where one
    // piece goes over into another.
    let deep = |at: [f32; 2], more: [f32; 2], k: f32| [at[0] + (more[0] - at[0]) * k, at[1] + (more[1] - at[1]) * k];
    let [near, far] = match part {
        0 => {
            // The belly hangs over the legs: its line lies in front of them. And its side stands before the wing: well before
            // one that goes behind it, for that comes out of the flank on this side of it.
            let (below, side) = (smooth(0.5, 0.95, -y), smooth(0.50, 0.60, v.rest[0].abs()) * smooth(0.74, 0.64, v.rest[1]));
            // (Not so the chin of a head that leans to a raised wing: its line would lie across the root of that like a hair.)
            let half = half(Vec3::from_slice(&v.rest));
            let below = below * (1.0 - ink.moves[(v.rest[0] < 0.0) as usize] * smooth(0.45, 0.30, half.distance(look::SHOULDER)) * smooth(0.60, 0.70, half.y));
            let back = ink.backs[(v.rest[0] < 0.0) as usize] * smooth(0.35, 0.45, v.rest[0].abs()) * smooth(0.76, 0.70, v.rest[1]);
            deep(deep(deep([0.005, 0.18], [0.002, 0.03], side), [-0.25, -0.24], back), [-0.10, -0.10], below)
        }
        // At the corners of the beak the face is as near as its line.
        1 => deep([0.01, 0.06], [-0.03, -0.02], smooth(0.70, 0.88, v.rest[0].abs() / look::BEAK_HALF)),
        2 => [0.01, 0.06],
        // (The back of the wing's rim touches the body, and has its line there all the same. Seen from the side all of it
        // does, up to the shoulder. One that holds something leans on the flesh the more, the closer to the shoulder. And
        // behind one that moves the flesh draws back, see `retreat`.)
        3 | 4 => {
            let holds = ink.grips[part as usize - 3];
            let back = smooth(0.0, -0.10, v.rest[2]) * (1.0 - holds);
            let edge = deep([0.002, 0.022], deep([-0.03, -0.01], [-0.11, -0.09], root), holds);
            deep(deep(edge, [-0.20, -0.19], back.max(lies).max(over)), [0.05, 0.22], root * (1.0 - on.max(holds)))
        }
        _ => [0.004, 0.05],
    };
    // It begins a little inside, where the piece covers it: else a pixel here and there would shine through between them,
    // for the piece has more corners there than its line.
    let inside = w.min(if near > 0.0 { 0.5 } else { 0.15 });
    [(-inside, near), (w, far)].map(|(w, back)| Vert { pos: [v.pos[0] + x * w, v.pos[1] - y * w, v.pos[2] - back, 0.0], col: [r, g, b, 255.0], ..*v })
}

/// The middle of the outer rim over one side of a triangle, as if the side was a piece of a circle: if that can be seen.
/// `on`: its corners; `out`: the rim there.
fn bow(on: [&Vert; 2], out: [&Vert; 2]) -> Option<Vert> {
    let [n, m] = on.map(|v| Vec2::new(v.nrm[0], -v.nrm[1]).normalize_or_zero());
    let way = Vec2::new(on[1].pos[0] - on[0].pos[0], on[1].pos[1] - on[0].pos[1]);
    let high = (m - n).dot(way) / 8.0;
    if high.abs() < 0.12 {
        return None;
    }
    let high = (n + m).normalize_or_zero() * high.clamp(-1.0, 3.0);
    let half = |a: [f32; 4], b: [f32; 4]| ((f32x4::from(a) + f32x4::from(b)) * f32x4::splat(0.5)).to_array();
    let pos = half(out[0].pos, out[1].pos);
    Some(Vert { pos: [pos[0] + high.x, pos[1] + high.y, pos[2], 0.0], nrm: on[0].nrm, col: half(out[0].col, out[1].col), rest: on[0].rest })
}

/// Adds up which way the triangles around each corner face, the large ones more: right, down and near, where nearness
/// still counts in duck units. `front`: whether each of them faces us.
fn lean(verts: &mut [Vert], idx: &[u32], front: &mut Vec<bool>) {
    front.clear();
    // Four triangles at a time: first corner, second, third.
    let mut four = idx.chunks_exact(12);
    for t in &mut four {
        let at = |c: usize| f32x4::transpose([0, 3, 6, 9].map(|i| f32x4::from(verts[t[i + c] as usize].pos)));
        let (a, b, c) = (at(0), at(1), at(2));
        let (bx, by, bz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (cx, cy, cz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let near = by * cx - bx * cy;
        front.extend(near.to_array().map(|z| z > 0.0));
        let n = f32x4::transpose([bz * cy - by * cz, bz * cx - bx * cz, near, f32x4::ZERO]);
        for (t, n) in t.chunks_exact(3).zip(n) {
            for &i in t {
                let v = &mut verts[i as usize].nrm;
                *v = (f32x4::from(*v) + n).to_array();
            }
        }
    }
    for t in four.remainder().chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_slice(&verts[i as usize].pos));
        let (b, c) = (b - a, c - a);
        front.push(b.y * c.x - b.x * c.y > 0.0);
        for &i in t {
            let v = &mut verts[i as usize].nrm;
            let n = [b.z * c.y - b.y * c.z, b.z * c.x - b.x * c.z, b.y * c.x - b.x * c.y];
            (0..3).for_each(|k| v[k] += n[k]);
        }
    }
}

/// How many pixels of movement a change of colour is worth: when a colour is changed altogether, a hundredth of that is
/// about as much as an eye can see.
const HUE: f32 = 25.0;
/// A `mark` remembers one corner in so many: of everything that moves by itself there are some.
const SOME: usize = 16;
/// So far behind a border (duck units) what was seen before it is still drawn (see `only`): farther than a breath moves it.
const SLACK: f32 = 0.03;

/// How far (pixels) what is painted on the skin has moved from one picture to another, in the order of `Rig::painted`.
fn twitch(now: &Sight, was: &Sight, blush: f32, unit: f32) -> [f32; 7] {
    let [[a, c], [b, d]] = now.moved(was, HUE / unit).map(|m| m.map(|m| m * unit));
    let round = |i: usize, m: f32| if now.roams(i) || was.roams(i) { m } else { 0.0 };
    [a, b, c, d, blush * HUE * 0.5, round(0, a.max(c)), round(1, b.max(d))]
}

/// A number that is another one as soon as a prop is painted differently.
fn stamp(m: &Mesh, paint: &Paint) -> u64 {
    let mut h = paint.skin.as_ref().map_or(0, |t| Rc::as_ptr(t) as u64);
    let mut add = |a: u32, b: u32| h = (h.rotate_left(5) ^ (a as u64 | (b as u64) << 32)).wrapping_mul(0x517C_C1B7_2722_0A95);
    add(m.idx.len() as u32, paint.gloss as u32 | (paint.baked as u32) << 8);
    add(paint.glow.to_bits(), 0);
    m.col.iter().for_each(|c| {
        add(c.x.to_bits(), c.y.to_bits());
        add(c.z.to_bits(), 0);
    });
    m.uv.iter().for_each(|t| add(t.x.to_bits(), t.y.to_bits()));
    h
}

/// How far food on its way down the throat pushes the skin out. `g`: how far down it is.
fn swallowed(g: f32, rest: Vec3) -> f32 {
    if rest.z <= 0.0 {
        return 0.0;
    }
    // The further down, the wider and flatter: in the belly it is lost.
    let q = Vec2::new(rest.x / (0.15 + 0.19 * g), (rest.y - look::NECK.y - 0.06 + 0.52 * g) / (0.10 + 0.14 * g));
    (0.14 - 0.09 * g) * (-q.length_squared()).exp() * smooth(0.0, 0.2, g) * smooth(1.0, 0.6, g)
}

/// The same for all that it has eaten: that makes a pear of it. The waist stays, and so does the back.
fn stuffed(belly: f32, rest: Vec3) -> f32 {
    let y = (rest.y - look::NODES[Node::Belly as usize].0.y) / 0.30;
    0.14 * belly * (-y * y).exp() * smooth(-0.55, -0.05, rest.z)
}

fn region(part: Part, p: Vec3) -> Region {
    match part {
        Part::BeakTop | Part::BeakLow => Region::Beak,
        Part::WingL => Region::WingL,
        Part::WingR => Region::WingR,
        Part::FootL => Region::FootL,
        Part::FootR => Region::FootR,
        // Its hem lies on the skin: that is still the head.
        Part::Tuft => if p.y > SCALP.y + 0.02 { Region::Tuft } else { Region::Head },
        Part::Skin => {
            if tail(p) > 0.5 {
                // It stands up as high as the cheeks.
                Region::Butt
            } else if p.y > look::NECK.y {
                // Cheeks: low on the head, off the middle, not behind the ears.
                if p.y < look::EYE[1] + 0.02 && p.x.abs() > look::EYE[0] * 0.75 && p.z > -0.12 {
                    if p.x > 0.0 { Region::CheekL } else { Region::CheekR }
                } else {
                    Region::Head
                }
            } else if p.z < -0.05 && p.y > look::TRUNK[0].y {
                Region::Back
            } else if p.z < -0.20 {
                Region::Butt
            } else {
                // Low on its side, behind the wing, it is still its belly: that is seen from the front, too.
                Region::Belly
            }
        }
    }
}

#[cfg(test)]
impl Rig {
    /// The picture just made once more, in colours of one's own. `who` is asked for them with the material, the spot on
    /// the duck at rest, and the paint if it is a prop.
    pub(crate) fn fronts(&self, w: usize, h: usize, who: impl Fn(u8, Vec3, Option<&Paint>) -> [f32; 3]) -> Vec<[u8; 4]> {
        let (own, all) = (self.duck.1 as u32 / 3, self.mats.len() as u32);
        let tris: Vec<u32> = self.seen.as_ref().map_or_else(|| (0..own).collect(), |s| s.to_vec()).into_iter().chain(own..all).collect();
        let idx: Vec<u32> = tris.iter().flat_map(|t| &self.idx[*t as usize * 3..][..3]).copied().collect();
        let mats: Vec<u8> = tris.iter().map(|t| self.mats[*t as usize]).collect();
        let mut out = vec![[0; 4]; w * h];
        let mut verts = self.verts.clone();
        self.depths.iter().for_each(|(i, z)| verts[*i as usize].pos[2] = *z);
        let paint = |m: u8| (m >= PROPS).then(|| &self.paints[(m - PROPS) as usize]);
        Raster::new(w, h).draw(&verts, &idx, &mats, &[], None, &mut out, &crate::raster::each(|s| who(s.mat, Vec3::from_slice(&s.rest), paint(s.mat))));
        out
    }
    /// Does this foot (0: the one on the right) hang on the belly in the picture just made? Then skin is seen right beside it or
    /// above it. (Nor does a foot float that is not seen at all.)
    pub(crate) fn hangs(&self, w: usize, h: usize, i: usize) -> bool {
        let own = Part::FootL as u8 + i as u8;
        let who = self.fronts(w, h, |m, _, _| [m == own, m == SKIN, false].map(|b| b as u8 as f32));
        let foot: Vec<usize> = (0..who.len()).filter(|k| who[*k][0] > 127).collect();
        foot.is_empty() || foot.iter().any(|k| [k - 1, k - 2, k + 1, k + 2, k - w, k - 2 * w].into_iter().any(|k| who[k][1] > 127))
    }
}

#[cfg(test)]
pub(crate) mod folds;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::Eye;

    fn within([left, right, low, high]: [f32; 4], u: f32, v: f32) -> bool {
        u > left && u < right && v > low && v < high
    }

    /// Beyond their places nobody asks for eyes and brows any more. If this fails, they have grown: then `Ready::new` has to
    /// say how far they reach, or `EYE`, `BROW` or `REACH` have to be larger.
    #[test]
    fn eyes_and_brows_stay_in_their_places() {
        let k = look::colours();
        let stays = |s: &Sight, f: &Face| {
            for (i, u, v) in (0..2).flat_map(|i| (-40..=40).flat_map(move |u| (-40..=40).map(move |v| (i, u as f32 * 0.01, v as f32 * 0.01)))) {
                let home = within(EYE, u, v) || f.brow > 0.01 && within(BROW, u, v);
                if u.abs() >= REACH[0] || v.abs() >= REACH[1] || !home && !s.roams(i) || !s.places(i).into_iter().flatten().any(|b| within(b, u, v)) {
                    assert_eq!(s.at(i, u, v, &k).1, 0.0, "{f:?} at {u} {v}");
                }
            }
        };
        let brows = [-1.0, 0.0, 1.0].map(|worry| Face { brow: 1.0, worry, ..Face::CALM });
        let mut faces: Vec<Face> = crate::mien::ALL.iter().map(|m| m.1.face).collect();
        for e in [Eye::OPEN, Eye::HAPPY, Eye::ASLEEP, Eye::SLEEPY, Eye::SAD, Eye::SQUEEZE, Eye::DIZZY, Eye::HEART] {
            faces.extend(brows.map(|f| Face { eye: [Eye { size: 1.1, ..e }; 2], ..f }));
        }
        for (f, unit) in faces.into_iter().zip([74.0, 100.0, 134.0].into_iter().cycle()) {
            for look in [f.look, [1.0; 2], [-1.0; 2]] {
                // Eyes that look far aside are not crossed as well.
                let f = Face { look, cross: if look == f.look { 3.0 } else { f.cross }, ..f };
                stays(&Sight::new(&f, [face::Lens::flat(unit); 2]), &f);
            }
        }
        // Seen on the duck, that looks around a little.
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        for (m, yaw) in crate::mien::ALL.iter().flat_map(|m| [-0.9, -0.3, 0.0, 0.5, 1.4].map(|yaw| (m, yaw))) {
            rig.bend(&Pose { face: m.1.face, yaw, head: Vec3::new(yaw * 0.2, yaw * -0.3, yaw * 0.2), ..Pose::default() }, &Soft::default(), &cam);
            stays(&rig.sight, &m.1.face);
        }
        // The largest eyes there are, on skin that fingers draw out as far as it goes.
        let wide = Face { eye: [Eye { upper: 1.25, lower: 1.2, size: 1.1, ..Eye::OPEN }; 2], ..brows[2] };
        let all = [wide, Face { look: [1.0, -1.0], tears: 1.0, ..brows[2] }, Face { look: [-1.0, 1.0], ..Face::both(Eye { size: 1.1, ..Eye::HEART }) }];
        let spots = [(Region::CheekL, [0.52, 1.08, 0.33]), (Region::CheekL, [0.42, 1.27, 0.46]), (Region::Head, [0.30, 1.52, 0.42]), (Region::Beak, [0.20, 1.12, 0.80])];
        for ((region, at), i) in spots.into_iter().flat_map(|s| (0..16).map(move |i| (s, i))) {
            let (y, x) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            let mut soft = Soft::default();
            soft.grab(region, at.into(), gradient(&look::skin, at.into()));
            for _ in 0..30 {
                soft.step(1.0 / 60.0, &Rig::anchors(&Pose::default()), Vec3::ZERO);
                soft.held().unwrap().pull.x = Vec3::new(x, y, 0.3) * (crate::soft::flesh(region).reach * (i / 8 + 1) as f32 * 0.5);
            }
            for face in all {
                rig.bend(&Pose { face, ..Pose::default() }, &soft, &cam);
                stays(&rig.sight, &face);
            }
        }
    }

    /// Whoever just stands there and looks around, now and then blinking, is drawn as quickly as can be.
    #[test]
    fn a_calm_eye_stays_at_home() {
        for (x, y) in (-4..=4).flat_map(|x| (-4..=4).map(move |y| (x as f32 * 0.25, y as f32 * 0.25))) {
            for lid in 0..=4 {
                let eye = Eye::OPEN.mix(Eye::OPEN.shut(), lid as f32 * 0.25);
                let s = Sight::new(&Face { look: [x, y], ..Face::both(eye) }, [face::Lens::flat(100.0); 2]);
                assert!(!s.roams(0) && !s.roams(1), "looking at {x} {y}, its lids {lid} quarters shut");
            }
        }
        let rig = Rig::new();
        let count = |bits: u8| rig.zones.iter().filter(|z| **z & bits != 0).count();
        println!("triangles: eyes {}, brows {}, all around {}, bent sharply {}, of {}", count(EYES), count(BROWS), count(ROUND[0] | ROUND[1]), count(SHARP), rig.zones.len());
    }

    /// `bend` moves all corners in a hurry, `way` tells of one spot at leisure how it gets onto the stage.
    #[test]
    fn a_quick_bend_is_a_right_bend() {
        let (mut rig, mut soft, cam) = (Rig::new(), Soft::default(), Cam::new(200.0, 300.0, 100.0, TILT));
        let mut p = Pose { yaw: 0.3, pitch: -0.2, roll: 0.4, squash: 0.9, at: Vec2::new(0.2, 0.4), tail: Vec2::new(0.5, 0.8), ..Pose::default() };
        (p.face.smile, p.hips, p.lean) = (0.0, Vec3::new(0.05, 0.02, 0.0), Vec3::new(0.1, 0.2, -0.1));
        (p.head, p.crane) = (Vec3::new(0.2, -0.4, 0.3), Vec3::new(0.02, 0.05, 0.03));
        (p.wing[0].raise, p.wing[1].swing) = (1.2, 0.5);
        (p.foot[0].at, p.foot[1].pitch) = (Vec3::new(0.1, 0.2, 0.0), 0.4);
        for (region, at) in [(Region::CheekL, look::NODES[Node::CheekL as usize].0), (Region::WingR, look::NODES[Node::WingR as usize].0), (Region::Tuft, look::NODES[Node::Tuft as usize].0)] {
            soft.grab(region, at, Vec3::Z);
            soft.shake(Vec3::new(1.0, 2.0, 0.5));
            for i in 0..12 {
                if let Some(q) = soft.held() {
                    q.pull.x = Vec3::new(0.02, 0.01, 0.01) * i as f32;
                }
                let mut p = p;
                soft.sway(&mut p, 0.01);
                soft.step(0.01, &Rig::anchors(&p), Vec3::ZERO);
            }
            rig.bend(&p, &soft, &cam);
            let spots = rig.parts.iter().flat_map(|b| b.mesh.pos.clone());
            for (i, spot) in spots.enumerate().step_by(37) {
                let (part, way, swing) = rig.way(&p, &soft, spot, None);
                let right = cam.see(way.transform_point3(spot + swing + soft.on(part).give(spot)));
                let over = LIMBS.iter().position(|l| *l == part).map_or(0.0, |i| rig.over[i] * free(part, rig.verts[i].rest));
                let leg = (part == Part::FootL) as u8 as f32 * SHORT * Frame::of(&p, Some(&soft)).step(&p, 0).before * (1.0 - footward(spot));
                let right = Vec3::from_slice(&right) + Vec3::Z * (lifted(part, rig.lies) + over + leg);
                let off = right.distance(Vec3::from_slice(&rig.verts[i].pos));
                assert!(off < 0.02, "{part:?} at {spot} is {off} pixels off");
            }
        }
    }

    /// The same for a belly that is round with food: fingers at its side find the flesh where it is to be seen.
    #[test]
    fn a_full_belly_is_where_fingers_find_it() {
        let (mut rig, soft, cam) = (Rig::new(), Soft::default(), Cam::new(200.0, 300.0, 100.0, TILT));
        let mut p = Pose { yaw: 0.3, squash: 0.95, belly: 1.0, ..Pose::default() };
        p.face.smile = 0.0;
        rig.bend(&p, &soft, &cam);
        for (i, spot) in rig.parts[Part::Skin as usize].mesh.pos.iter().enumerate().step_by(23) {
            let (_, way, swing) = rig.way(&p, &soft, *spot, None);
            let right = cam.see(way.transform_point3(*spot + swing));
            let off = Vec3::from_slice(&right).distance(Vec3::from_slice(&rig.verts[i].pos));
            assert!(off < 0.02, "{spot} is {off} pixels off");
        }
    }

    /// What leans on its belly (a board in its wings) learns before the picture is made where the belly will be in it: round
    /// from a meal, with a breath, a bite on its way down, a finger in it, and all of that swinging.
    #[test]
    fn what_leans_on_its_belly_knows_where_it_is() {
        let (mut rig, mut soft, cam) = (Rig::new(), Soft::default(), Cam::new(200.0, 300.0, 100.0, TILT));
        soft.grab(Region::Belly, look::NODES[Node::Belly as usize].0, Vec3::Z);
        soft.shake(Vec3::new(1.0, 2.0, 1.5));
        for i in 0..24 {
            if let Some(q) = soft.held() {
                q.pull.x = Vec3::new(0.006, 0.004, 0.01) * i as f32;
            }
            let mut p = Pose { yaw: 0.2, squash: 0.92, breath: 1.4, belly: 0.6, gulp: i as f32 / 24.0, head: Vec3::new(-0.1, 0.2, 0.1), ..Pose::default() };
            p.face.smile = 0.0;
            soft.sway(&mut p, 0.01);
            soft.step(0.01, &Rig::anchors(&p), Vec3::ZERO);
            let skin = &rig.parts[Part::Skin as usize].mesh;
            let (at, spots): (Vec<usize>, Vec<(Vec3, Vec3)>) = skin.pos.iter().zip(&skin.nrm).enumerate().filter(|(_, (p, _))| p.z > 0.3 && p.x.abs() < 0.4 && p.y > 0.2 && p.y < 0.95).map(|(i, (p, n))| (i, (*p, *n))).unzip();
            assert!(at.len() > 50);
            let right: Vec<[f32; 4]> = rig.front(&p, &soft, &spots).map(|b| cam.see(b)).collect();
            rig.bend(&p, &soft, &cam);
            for (i, right) in at.into_iter().zip(right) {
                let off = Vec3::from_slice(&right).distance(Vec3::from_slice(&rig.verts[i].pos));
                assert!(off < 0.5, "{} is {off} pixels off", rig.parts[Part::Skin as usize].mesh.pos[i]);
            }
        }
    }

    /// Every corner of the duck in the picture, with the part it belongs to and where it is at rest.
    fn corners(rig: &Rig) -> Vec<(Part, Vec3, Vec2)> {
        let all = rig.parts.iter().flat_map(|b| b.mesh.pos.iter().map(|p| (b.part, *p)));
        all.zip(&rig.verts).map(|((part, rest), v)| (part, rest, Vec2::new(v.pos[0], v.pos[1]))).collect()
    }

    /// The tail reaches as high as the cheeks. Still it grows out of the body: a nod must not drag it along, and who pulls
    /// at it has hold of its behind.
    #[test]
    fn the_tail_does_not_follow_the_head() {
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        let still = corners(&rig);
        // (Its foot goes over into the back, and that turns a little with the neck.)
        let of_tail = |part: Part, p: Vec3| part == Part::Skin && p.z < -0.82 && p.y > 0.60;
        assert!(still.iter().filter(|c| of_tail(c.0, c.1)).count() > 20);
        for head in [Vec3::X * 0.6, Vec3::X * -0.6, Vec3::Y * 0.9, Vec3::new(0.3, -0.9, 0.4)] {
            rig.bend(&Pose { head, ..Pose::default() }, &Soft::default(), &cam);
            for ((part, rest, was), (.., is)) in still.iter().zip(corners(&rig)).filter(|(c, _)| of_tail(c.0, c.1)) {
                assert!(was.distance(is) < 0.6, "at {rest} it moves by {} pixels with {head}", was.distance(is));
                assert_eq!(region(*part, *rest), Region::Butt, "at {rest}");
            }
        }
    }

    /// What it holds in its wings or has at its feet stays there, however they are lifted.
    #[test]
    fn hooks_stay_on_wings_and_feet() {
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        for (raise, swing, lift, pitch, yaw) in [(0.0, 0.0, 0.0, 0.0, 0.0), (0.8, -1.35, 0.05, 0.6, -0.9), (1.6, 0.3, 0.17, -0.3, 0.6), (2.4, 0.0, 0.1, 1.0, 2.4)] {
            let wing = [crate::pose::Wing { raise, swing, ..Default::default() }; 2];
            let foot = [crate::pose::Foot { at: Vec3::new(0.0, lift, 0.05), pitch, ..Default::default() }; 2];
            let pose = Pose { wing, foot, yaw, ..Pose::default() };
            rig.bend(&pose, &Soft::default(), &cam);
            rig.pin(&pose, &Soft::default());
            let all = corners(&rig);
            for (hook, part) in [(Hook::WingL, Part::WingL), (Hook::WingR, Part::WingR), (Hook::FootL, Part::FootL), (Hook::FootR, Part::FootR)] {
                let rest = rig.hooks[hook as usize].rest;
                let drawn = all.iter().find(|c| c.0 == part && c.1 == rest).unwrap().2;
                let off = cam.at(rig.hook(hook).translation.into()).distance(drawn);
                assert!(off < 1.0, "{hook:?} is {off} pixels off with the wings raised by {raise}");
            }
        }
    }

    /// A low mood takes a little of the colour out of the tips of curl and wings, and gives it back; all else stays as it is,
    /// and nothing gets darker. (The blush goes as well, see `painted`.)
    #[test]
    fn only_colours_fade() {
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        let mut worn = |pale: f32| {
            rig.pale = pale;
            rig.bend(&Pose::default(), &Soft::default(), &cam);
            corners(&rig).iter().zip(&rig.verts).map(|(c, v)| (c.0, c.1, Vec3::from_slice(&v.col))).collect::<Vec<_>>()
        };
        let (bright, dull, again) = (worn(0.0), worn(1.0), worn(0.0));
        assert!(bright == again);
        let mut most = [0.0f32; PARTS];
        for ((part, p, a), (.., b)) in bright.iter().zip(&dull) {
            most[*part as usize] = most[*part as usize].max(a.distance(*b));
            assert!(b.y >= a.y - 0.002 && b.z >= a.z - 0.002, "{part:?} gets darker at {p}: {a} {b}");
        }
        for (part, most) in rig.parts.iter().map(|b| b.part).zip(most) {
            let tip = matches!(part, Part::Tuft | Part::WingL | Part::WingR);
            assert!(if tip { (0.03..0.10).contains(&most) } else { most == 0.0 }, "{part:?} fades by {most}");
        }
    }

    /// When it hangs, the curl grows out of the head as ever, bows without a fold, and lies low; but its tip does not close it
    /// to a ring on the head.
    #[test]
    fn a_curl_without_water_bows() {
        let rest = crest().pos;
        let ring = |o: &[Vec3], r: usize| {
            let own = &o[(HEM + r) * SIDES..][..SIDES];
            let c = own.iter().sum::<Vec3>() / SIDES as f32;
            (c, own.iter().map(|p| p.distance(c)).sum::<f32>() / SIDES as f32)
        };
        let axis = Vec3::new(crate::pose::LIMP.y, 0.0, -crate::pose::LIMP.x).normalize();
        let high = |o: &[Vec3]| o.iter().map(|p| p.y).fold(0.0, f32::max);
        for k in 1..=5 {
            let o = wilted(&rest, axis, crate::pose::LIMP.length() * k as f32 * 0.2);
            assert!(rest.iter().zip(&o).take((HEM + 1) * SIDES).all(|(a, b)| a == b), "{k}: its foot has moved");
            for r in 1..RINGS - 4 {
                let [(a, _), (b, thick), (c, _)] = [r - 1, r, r + 1].map(|r| ring(&o, r));
                let fold = (b - a).angle_between(c - b) * thick / (0.5 * a.distance(c));
                assert!(fold < 0.70, "{k}: at ring {r} it folds, {fold}");
            }
            let gap = look::skin(ring(&o, RINGS - 1).0);
            assert!(gap > 0.05, "{k}: its tip is {gap} from the head");
            assert!(k < 5 || high(&o) < high(&rest) - 0.05, "it does not hang: {} high, and {} at rest", high(&o), high(&rest));
        }
    }

    /// The curl swings until it is still, less and less: at no moment is a corner of it nowhere.
    #[test]
    fn a_curl_that_hardly_tips_stays_whole() {
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        for n in 1..=40 {
            let far = 10f32.powi(-n);
            for tuft in [Vec2::new(far, 0.0), Vec2::new(-far, far)] {
                rig.bend(&Pose { tuft, ..Pose::default() }, &Soft::default(), &cam);
                let lost = rig.verts.iter().filter(|v| v.pos.iter().any(|x| !x.is_finite())).count();
                assert!(lost == 0, "tipped by {far:e}: {lost} corners are nowhere");
            }
        }
    }

    /// The duck as people see it on white paper, its feet near the lower edge; and which piece is where: 0 none, else one more
    /// than in `Part`.
    fn shot(rig: &mut Rig, pose: &Pose, unit: f32, (w, h): (usize, usize)) -> (Vec<[u8; 4]>, Vec<u8>) {
        rig.bend(pose, &Soft::default(), &Cam::new(w as f32 * 0.5, h as f32 * 0.93, unit, TILT));
        let mut out = vec![[255; 4]; w * h];
        rig.draw(&mut Raster::new(w, h), &mut out, pose, true, unit);
        let who = rig.fronts(w, h, |m, _, _| [(m as f32 + 1.0) * 10.0 / 255.0, 0.0, 0.0]);
        (out, who.iter().map(|c| if c[0] % 10 == 0 { c[0] / 10 } else { 0 }).collect())
    }
    fn light(c: &[u8; 4]) -> u32 {
        c[..3].iter().map(|c| *c as u32).sum()
    }

    /// A wing that is lifted or swung on the side that is turned to us lies on the body and not in it: what is out of its root
    /// is all to be seen, and it has its line where it lies on the body as well.
    #[test]
    fn a_wing_that_moves_lies_on_the_body() {
        let (mut rig, size) = (Rig::new(), (340, 300));
        let mut bad = vec![];
        for (yaw, i) in [(-0.9, 0), (-0.5, 0), (0.0, 0), (0.0, 1), (0.5, 1), (0.9, 1)] {
            for (raise, swing) in [(0.7, 0.0), (1.4, 0.0), (2.0, 0.4), (0.0, 0.8), (0.0, 1.5), (0.5, -0.8), (0.9, 1.2)] {
                let mut pose = Pose { yaw, ..Pose::default() };
                pose.wing[i] = Wing { raise, swing, twist: 0.0 };
                let (out, who) = shot(&mut rig, &pose, 100.0, size);
                // The same wing with nothing before it. (Seen from the front a raised one is behind the cheek.)
                let own = Part::WingL as u8 + i as u8;
                rig.seen = Some((0..).zip(&rig.mats).filter(|(_, m)| **m == own).map(|(t, _)| t).collect::<Vec<u32>>().into());
                let alone = rig.fronts(size.0, size.1, |_, at, _| [0.17, 0.26, 9.0].map(|d| (look::down_wing(at) > d) as u8 as f32));
                let skin = |k: usize| who[k] == SKIN + 1;
                let all = alone.iter().filter(|c| c[0] == 255).count();
                let sunk = alone.iter().enumerate().filter(|(k, c)| c[0] == 255 && skin(*k)).count();
                let edge: Vec<usize> = (0..alone.len()).filter(|k| alone[*k][1] == 255 && who[*k] == own + 1 && [k - 3, k + 3, k - 3 * size.0, k + 3 * size.0].into_iter().any(skin)).collect();
                let bare = edge.iter().filter(|k| !(0..25).any(|j| light(&out[*k + j % 5 + j / 5 * size.0 - 2 - 2 * size.0]) < 645)).count();
                if sunk * 50 > all && (yaw != 0.0 || raise < 1.0) || bare * 20 > edge.len() {
                    bad.push(format!("wing {i} turned by {yaw}, raised {raise}, swung {swing}: of {all} pixels {sunk} are in the body, and {bare} of {} at its edge have no line", edge.len()));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// It beats its wings many times a second when it flaps, and scratches its cheek as fast. Neither wing comes and goes before
    /// its face then: those that flap are always behind it, the one that scratches always before it.
    #[test]
    fn no_wing_comes_and_goes_before_its_face() {
        let (mut rig, size, mut bad) = (Rig::new(), (340, 300), vec![]);
        let skin: Rc<[u32]> = (0..).zip(&rig.mats).filter(|(_, m)| **m == SKIN).map(|(t, _)| t).collect();
        // How many pixels of its face the wing `i` covers.
        let mut covers = |wing: [Wing; 2], head: Vec3, i: usize| {
            let (_, who) = shot(&mut rig, &Pose { wing, head, ..Pose::default() }, 100.0, size);
            rig.seen = Some(skin.clone());
            let face = rig.fronts(size.0, size.1, |_, at, _| [(at.y > look::NECK.y + 0.06) as u8 as f32; 3]);
            who.iter().zip(&face).filter(|(w, f)| **w == Part::WingL as u8 + i as u8 + 1 && f[0] == 255).count()
        };
        for (n, swing) in (0..=10).flat_map(|n| [-0.6, -0.3, 0.0, 0.3, 0.6].map(|s| (n, s))) {
            let raise = 0.4 + 0.15 * n as f32;
            let flaps = Wing { raise, swing, twist: 0.0 };
            for i in [0, 1] {
                let much = covers([flaps, Wing { swing: 0.5 * swing, ..flaps }], Vec3::ZERO, i);
                if much > 40 { bad.push(format!("both raised {raise:.2}, swung {swing}: wing {i} covers {much} pixels of its face")) }
            }
        }
        for (n, i) in (0..=6).flat_map(|n| [(n, 0), (n, 1)]) {
            let (raise, mut wing) = (-0.42 + 0.02 * n as f32, [Wing::default(); 2]);
            wing[i] = Wing { raise, swing: 2.34 + 0.01 * n as f32, twist: 0.0 };
            let much = covers(wing, Vec3::new(0.0, 0.15, -0.20) * [1.0, -1.0][i], i);
            if much < 100 { bad.push(format!("it scratches with wing {i} raised {raise:.2}: that covers only {much} pixels of its face")) }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// Where the line of a wing runs out on the body it takes after the plumage, under a lamp as well: it does not end in a
    /// white stroke there.
    #[test]
    fn under_a_lamp_no_line_ends_white() {
        let (w, h, unit) = (340, 300, 100.0);
        let (mut rig, cam) = (Rig::new(), Cam::new(170.0, 280.0, unit, TILT));
        let (balls, mut bad) = (Rc::new(rig.balls.clone()), vec![]);
        for (yaw, i) in [(-0.6, 0), (0.0, 0), (0.0, 1), (0.6, 1)] {
            for (raise, swing) in [(0.2, 0.0), (0.5, 0.3), (0.9, 0.0), (1.4, 0.4), (0.3, -0.6), (0.0, 0.9)] {
                let mut pose = Pose { yaw, ..Pose::default() };
                pose.wing[i] = Wing { raise, swing, twist: 0.0 };
                rig.bend(&pose, &Soft::default(), &cam);
                rig.relight(&balls, &[]);
                let mut out = vec![[226, 232, 238, 255]; w * h];
                rig.draw(&mut Raster::new(w, h), &mut out, &pose, true, unit);
                // (Below its eyes: in those there is a white light.)
                let white = out[w * 170..].iter().filter(|c| c[2] > 251).count();
                if white > 0 { bad.push(format!("wing {i}, turned by {yaw}, raised {raise}, swung {swing}: {white} pixels")) }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// After something hot its wings are as red as the body behind them, wherever they are.
    #[test]
    fn a_hot_duck_has_hot_wings() {
        let (mut rig, size) = (Rig::new(), (340, 300));
        for (yaw, raise, i) in [(0.0, 0.0, 0), (0.0, 0.0, 1), (0.6, 0.0, 1), (-0.6, 1.4, 0), (0.0, 1.4, 1)] {
            let mut pose = Pose { yaw, ..Pose::default() };
            pose.wing[i].raise = raise;
            let mut redder = [[0.0f32; 2]; 2];
            for (hot, own) in [0.0, 1.0].into_iter().zip(&mut redder) {
                let (out, who) = shot(&mut rig, &Pose { flush: hot, ..pose }, 100.0, size);
                for (part, own) in [Part::WingL as u8 + 1 + i as u8, SKIN + 1].into_iter().zip(own) {
                    let some: Vec<f32> = out.iter().zip(&who).filter(|(_, w)| **w == part).map(|(c, _)| c[0] as f32 - c[1] as f32).collect();
                    *own = some.iter().sum::<f32>() / some.len() as f32;
                }
            }
            let [wing, skin] = [0, 1].map(|k| redder[1][k] - redder[0][k]);
            assert!(wing > 0.5 * skin && skin > 30.0, "wing {i} turned by {yaw}, raised {raise}, gets {wing:.1} redder, and the body {skin:.1}");
        }
    }

    /// What stands in a tub is drawn down to the water and no further; and while it only breathes there is nothing to do about that.
    #[test]
    fn nothing_is_drawn_below_the_water() {
        let (w, h, unit, y) = (340, 300, 100.0, 0.5);
        let (mut rig, mut other, cam) = ((Rig::new(), Raster::new(w, h)), (Rig::new(), Raster::new(w, h)), Cam::new(170.0, 280.0, unit, TILT));
        let mut kept = vec![[0; 4]; w * h];
        rig.1.still = 0.0;
        let mut was: Option<Rc<[u32]>> = None;
        for n in 0..90 {
            let mut pose = Pose { yaw: 0.2, ..Pose::default() };
            // First it breathes, then it dives.
            pose.squash = 1.0 + 0.008 * (n as f32 * 0.1).sin();
            pose.at.y = -(n as f32 - 40.0).max(0.0) * 0.012;
            rig.0.bend(&pose, &Soft::default(), &cam);
            rig.0.above(y, &cam);
            let seen = rig.0.seen.clone().unwrap();
            if let (Some(was), true) = (&was, n < 40 && n > 20) {
                assert!(Rc::ptr_eq(was, &seen), "picture {n}: it only breathes");
            }
            // Whatever is drawn reaches above the water, and all that is above is drawn.
            let at = |i: u32| { let p = rig.0.verts[i as usize].pos; cam.place(Vec2::new(p[0], p[1]), p[2]).y };
            let mut drawn = seen.iter().peekable();
            for (t, k) in rig.0.idx[..rig.0.duck.1].chunks_exact(3).enumerate() {
                let high = k.iter().map(|i| at(*i)).fold(f32::MIN, f32::max);
                let is = drawn.next_if(|d| **d == t as u32).is_some();
                assert!(if is { high > y - SLACK } else { high <= y }, "picture {n}: a piece as high as {high:.3}, drawn: {is}");
            }
            was = Some(seen);
            rig.0.renew(&mut rig.1, &mut kept, &[], &pose, true, unit);
            // The same as if every picture were made anew, and above the water the same as without any.
            let mut whole = vec![[0; 4]; w * h];
            other.0.bend(&pose, &Soft::default(), &cam);
            other.0.draw(&mut other.1, &mut whole, &pose, true, unit);
            let line = (cam.y - (y + 0.14) * unit) as usize * w;
            let off = kept[..line].iter().zip(&whole).filter(|(a, b)| (0..4).any(|c| a[c].abs_diff(b[c]) > 12)).count();
            assert!(off < 12, "picture {n}: {off} pixels above the water are not as they were");
        }
        // Whoever does not ask for it has all of it back.
        let pose = Pose::default();
        rig.0.bend(&pose, &Soft::default(), &cam);
        assert!(rig.0.seen.is_none());
    }

    /// The nearest dot to a place on it is that place.
    #[test]
    fn what_sticks_to_it_lies_on_it() {
        let rig = Rig::new();
        for part in [Part::Skin, Part::FootL, Part::FootR, Part::WingL] {
            let m = rig.flesh(part);
            for k in m.idx.chunks_exact(3).step_by(37) {
                let [a, b, c] = [k[0], k[1], k[2]].map(|i| m.pos[i as usize]);
                let at = a * 0.5 + b * 0.3 + c * 0.2;
                let far = rig.lies(&rig.near(part, at)).distance(at);
                assert!(far < 0.004, "{far:.4} beside {at}");
                // Whoever looks only around there finds the same, also when that is not enough.
                let here = rig.around(part, at, 0.20);
                for from in [at, at + Vec3::new(0.05, 0.03, 0.08), at + Vec3::new(-0.30, 0.10, 0.02)] {
                    assert_eq!(rig.near_in(&here, from), rig.near(part, from), "{from}");
                }
            }
        }
        // And from a little outside it goes straight down.
        let from = Vec3::new(0.1, 0.45, 1.0);
        let on = rig.lies(&rig.near(Part::Skin, from));
        assert!((on - from).length() < look::skin(from) + 0.02 && look::skin(on).abs() < 0.01);
    }

    /// Only what has changed is drawn over the last picture. Wings that swing before the body leave nothing behind there, and
    /// when the body turns red, those that hold still turn red as well.
    #[test]
    fn a_wing_before_the_body_leaves_nothing_behind() {
        let (w, h, unit) = (340, 300, 100.0);
        let (mut own, mut other, cam) = ((Rig::new(), Raster::new(w, h)), (Rig::new(), Raster::new(w, h)), Cam::new(170.0, 280.0, unit, TILT));
        let mut kept = vec![[0; 4]; w * h];
        for n in 0..60 {
            let t = (n.min(25) + (n - 45).max(0)) as f32 / 30.0;
            let mut pose = Pose { yaw: 0.6, flush: ((n - 25) as f32 / 20.0).clamp(0.0, 1.0), ..Pose::default() };
            pose.wing[0] = Wing { raise: 0.8 * (t * 5.0).sin().max(0.0), swing: 1.1 * (t * 4.0).cos(), twist: 0.0 };
            pose.wing[1] = Wing { raise: 1.6 * (t * 4.0).sin().abs(), swing: 0.9 * (t * 6.0).sin(), twist: 0.0 };
            own.0.bend(&pose, &Soft::default(), &cam);
            own.0.renew(&mut own.1, &mut kept, &[], &pose, true, unit);
            let mut fresh = vec![[0; 4]; w * h];
            other.0.bend(&pose, &Soft::default(), &cam);
            other.0.draw(&mut other.1, &mut fresh, &pose, true, unit);
            let off = kept.iter().zip(&fresh).filter(|(a, b)| (0..4).any(|c| a[c].abs_diff(b[c]) > 12)).count();
            assert!(off < 12, "{off} pixels of picture {n} are of an older one");
        }
    }

    /// While it turns its head a little, the line around the corner of its mouth that comes to us stays whole, and when it
    /// smiles as well. (Drawn large: there it was seen to come and go in crumbs.)
    #[test]
    fn the_corners_of_its_mouth_keep_their_line() {
        let (mut rig, size) = (Rig::new(), (240, 420));
        let mut torn = vec![];
        for (nod, smile, side) in [-0.05, 0.0, 0.08].into_iter().flat_map(|n| [(n, 0.0, 1.0f32), (n, 0.0, -1.0), (n, 0.5, 1.0), (n, 0.5, -1.0)]) {
            for turn in (0..=14).map(|i| i as f32 * -0.02 * side) {
                let mut pose = Pose { head: Vec3::new(nod, turn, 0.0), ..Pose::default() };
                pose.face.smile = smile;
                let (out, who) = shot(&mut rig, &pose, 200.0, size);
                // In each row the last pixels of the beak on this side, from the tip of the corner down to where the chin begins.
                let mid = size.0 as isize / 2;
                let at = |x: isize, y: usize| (y * size.0) as isize + mid + x * side as isize;
                let beak = |x: isize, y: usize| [Part::BeakTop, Part::BeakLow].iter().any(|b| who[at(x, y) as usize] == *b as u8 + 1);
                let last = |y: usize| (-40..64).rev().find(|x| (0..5).all(|d| beak(x - d, y)));
                let ends: Vec<(usize, isize)> = (0..size.1).filter_map(|y| Some((y, last(y)?))).collect();
                let tip = ends.iter().enumerate().max_by_key(|(i, e)| (e.1, *i)).unwrap().0;
                let (mut gap, mut most, mut rows) = (0, 0, 0);
                for &(y, x) in ends[tip..].iter().take_while(|e| e.1 > ends[tip].1 - 24) {
                    // (The line is brown, not orange; what is half beak and half plumage is paler.)
                    let lined = (x - 1..=x + 3).any(|x| { let [r, g, b, _] = out[at(x, y) as usize]; r as i32 - (g as i32) < 106 && b <= 64 });
                    gap = if lined { 0 } else { gap + 1 };
                    (most, rows) = (most.max(gap), rows + 1);
                }
                assert!(rows > 8, "nod {nod}, smile {smile}, turn {turn:.2}: only {rows} rows looked at");
                if most > 2 {
                    torn.push(format!("nod {nod}, smile {smile}, turn {turn:.2}: {most} of {rows} rows one after the other have no line"));
                }
            }
        }
        assert!(torn.is_empty(), "{torn:#?}");
    }

    /// Sad, the corners of its beak hang down. However it bows and turns its head then, nothing red comes out over them: that is
    /// how it looks inside of its beak, which is shut. And the corner that comes to us stays round.
    #[test]
    fn a_sad_beak_shows_no_red_at_its_corners() {
        let (mut rig, size, mut bad) = (Rig::new(), (300, 300), vec![]);
        for (name, mien) in crate::mien::ALL.iter().filter(|m| ["sad", "wronged", "huffy", "low"].contains(&m.0)) {
            for (nod, turn) in [-0.1, -0.2, -0.3, -0.4, -0.55, -0.7].iter().flat_map(|n| [0.0, 0.3, 0.6, 0.8, 1.0, 1.1].map(|t| (*n, t))) {
                for side in [1.0, -1.0] {
                    let pose = Pose { face: mien.face, head: Vec3::new(nod, turn * side, 0.0), ..Pose::default() };
                    let (out, who) = shot(&mut rig, &pose, 200.0, size);
                    let beak = |x: usize| (0..size.1).map(move |y| y * size.0 + x).filter(|i| who[*i] == Part::BeakTop as u8 + 1 || who[*i] == Part::BeakLow as u8 + 1);
                    // What of the lower half lies above all of the upper one.
                    let red = (0..size.0).filter(|x| beak(*x).next().is_some_and(|i| who[i] == Part::BeakLow as u8 + 1 && out[i][0] < 190 && out[i][1] < 80)).count();
                    if red > 0 {
                        bad.push(format!("{name}, nod {nod}, turn {}: red in {red} columns", turn * side));
                    }
                    // So high it is a little before its end. (Further out there is the outline of the head.)
                    let end = |x: &usize| beak(*x).count() > 2;
                    let end = if side > 0.0 { (40..size.0 - 40).find(end) } else { (40..size.0 - 40).rev().find(end) }.unwrap();
                    let high = beak((end as f32 + 6.0 * side) as usize).count();
                    if turn == 0.8 && nod > -0.5 && nod < -0.15 && high < 16 {
                        bad.push(format!("{name}, nod {nod}, turn {}: a corner {high} pixels high ends in a point", turn * side));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// Held by its beak, and looked at from below, its chin is round: the cut at the root of the beak, as straight as a board,
    /// is not to be seen.
    #[test]
    fn its_chin_is_round_from_below() {
        use crate::pet::{Area, Pet, Pointer};
        use crate::util::Now;
        let (mut rig, w, h) = (Rig::new(), 500, 700);
        // How wide its lower half is a little above its lowest point, of all the width of the beak.
        let mut chin = |pose: &Pose, soft: &Soft| {
            rig.bend(pose, soft, &Cam::new(250.0, 600.0, 200.0, TILT));
            rig.draw(&mut Raster::new(w, h), &mut vec![[255; 4]; w * h], pose, true, 200.0);
            let who = rig.fronts(w, h, |m, _, _| [if m == Part::BeakTop as u8 { 0.5 } else if m == Part::BeakLow as u8 { 1.0 } else { 0.0 }, 0.0, 0.0]);
            let wide = |y: usize, from: u8| {
                let row = &who[y * w..][..w];
                row.iter().position(|c| c[0] >= from).map_or(0, |a| row.iter().rposition(|c| c[0] >= from).unwrap() + 1 - a)
            };
            let low = (0..h).rev().find(|y| wide(*y, 255) > 0).unwrap();
            wide(low - 8, 255) as f32 / (0..h).map(|y| wide(y, 127)).max().unwrap() as f32
        };
        let mean = |all: &[f32]| all.iter().sum::<f32>() / all.len() as f32;
        let up = [0.60, 0.75].map(|nod| chin(&Pose { head: Vec3::new(nod, 0.0, 0.0), ..Pose::default() }, &Soft::default()));
        let now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut pet = Pet::new(7, now);
        pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        pet.spot = Vec2::new(800.0, 600.0);
        pet.come_home();
        let (mut from, mut held) = (Vec2::ZERO, vec![]);
        for n in 0..=132 {
            // Up in less than half a second, and there it stays.
            let t = (n as f32 - 30.0) / 60.0;
            if n == 30 {
                from = pet.where_is(Vec3::new(0.0, 1.13, 0.86));
                pet.pointer(Pointer::Move(from));
                pet.pointer(Pointer::Down(from));
            }
            if n >= 30 {
                pet.pointer(Pointer::Move(from + Vec2::new(0.3, -1.1) * (t / 0.4).min(1.0) * pet.unit()));
            }
            pet.tick(1.0 / 60.0, now.later((n + 1) as f64 / 60.0));
            pet.frame();
            if t >= 0.7 && n % 6 == 0 {
                held.push(chin(&Pose { at: Vec2::ZERO, ..*pet.pose() }, &pet.soft));
            }
        }
        println!("its head tipped back {up:.2?}, held by its beak {held:.2?}");
        assert!(held.len() == 11 && mean(&held) < 0.68, "held by its beak its chin is as wide as {:.2} of it", mean(&held));
        assert!(mean(&up) < 0.72, "from below its chin is as wide as {:.2} of its beak", mean(&up));
    }

    /// Some of it is drawn nearer or further off than it is, so that one piece goes before the other. That does not count as
    /// movement: else it would ask for sixty pictures for a wing that hardly stirs, or for a quilt that rises and sinks beside
    /// its beak. Nor does the corner of its beak jump when something comes near.
    #[test]
    fn how_near_it_is_drawn_is_no_movement() {
        let (w, h, unit) = (340, 300, 100.0);
        let (mut rig, mut r, mut out, cam) = (Rig::new(), Raster::new(w, h), vec![[0; 4]; w * h], Cam::new(170.0, 280.0, unit, TILT));
        let stick = Mesh::tube(&[Vec3::ZERO, Vec3::X * 0.3], &|_| 0.03, 8, &|_| Vec3::ONE);
        for from_behind in [false, true] {
            let mut last: Option<(Vec<[f32; 4]>, Vec<f32>)> = None;
            for n in 0..90 {
                let mut pose = Pose { yaw: 0.3, ..Pose::default() };
                pose.wing[1].raise = 0.01 * n as f32;
                rig.bend(&pose, &Soft::default(), &cam);
                let corner = rig.lips.iter().map(|l| rig.verts[l.0 as usize].pos).max_by(|a, b| b[0].total_cmp(&a[0])).unwrap();
                let (aside, near) = if from_behind { (-20.0, 0.004 * n as f32 - 0.15) } else { (n as f32 - 70.0, 0.05) };
                rig.add(&stick, &Affine3A::from_translation(cam.place(Vec2::new(corner[0] + aside, corner[1]), corner[2] + near)), Paint::SOFT, &cam);
                let now: Vec<[f32; 4]> = rig.verts.iter().map(|v| v.pos).collect();
                rig.draw(&mut r, &mut out, &pose, true, unit);
                let lips = rig.lips.iter().map(|l| rig.depths[rig.depths.binary_search_by_key(&l.0, |d| d.0).unwrap()].1 - now[l.0 as usize][2]).collect();
                if let Some((was, had)) = last.replace((now.clone(), lips)) {
                    let way = now.iter().zip(&was).map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + ((a[2] - b[2]) * unit).powi(2)).sqrt()).fold(0.0, f32::max);
                    let stride = rig.stride.unwrap();
                    assert!(stride < way + 0.01, "picture {n}: it has moved by {way:.2} pixels, and says {stride:.2}");
                    let jump = last.as_ref().unwrap().1.iter().zip(&had).map(|(a, b)| (a - b).abs() * unit).fold(0.0, f32::max);
                    assert!(jump < 4.0 * way, "picture {n}: a corner of its beak is drawn {jump:.2} pixels nearer or further off than before, after a way of {way:.2}");
                }
            }
        }
    }

    /// Seen from behind and a little from the side, with the head turned back to us, the line between its tail and its back
    /// runs out where they are nearly one: it does not go on in steps, from corner to corner.
    #[test]
    fn the_line_beside_its_tail_has_no_steps() {
        let (mut rig, w, mut steps) = (Rig::new(), 420, 0);
        for (yaw, turn) in [(-2.35, 1.28), (2.35, -1.28), (-2.35, 0.8), (-2.6, 1.0), (2.6, -1.0)] {
            let pose = Pose { yaw, head: Vec3::new(0.0, turn, 0.0), ..Pose::default() };
            let (out, who) = shot(&mut rig, &pose, 200.0, (w, w));
            // Its back above the tail; and the tail itself, for that has a line.
            let far = |p: Vec3| p.distance(look::DRAKE[4].0);
            let own = rig.fronts(w, w, |m, at, _| [m == SKIN && at.z < BEHIND && at.y > 0.71 && (0.15..0.42).contains(&far(at)), m == SKIN && far(at) < 0.14, false].map(|b| b as u8 as f32));
            let back = |k: usize| own[k][0] == 255 && !(0..49).any(|i| own[k + i % 7 + i / 7 * w - 3 - 3 * w][1] == 255);
            // Darker than the plumage to both sides of it.
            let line = |k: usize| [1, w, w + 1, w - 1].map(|d| [k - d * 4, k + d * 4]).into_iter().any(|s| s.into_iter().all(|s| who[s] == SKIN + 1 && light(&out[k]) + 70 < light(&out[s])));
            steps += (0..own.len()).filter(|k| back(*k) && line(*k)).count();
        }
        assert!(steps < 12, "{steps} pixels of a line beside its tail");
    }

    /// With its beak on the ground it nibbles, ten times a second. The line between the back of its head and its back does not flicker
    /// along with that, now faint, now as strong as against the desktop.
    #[test]
    fn a_nibbling_head_has_a_steady_line() {
        let (mut rig, w) = (Rig::new(), 460);
        for side in [1.0, -1.0] {
            // (As it is on its walks and by itself; from the first nibble to the last, thirty pictures a second.)
            let all: Vec<usize> = (0..48).map(|n| {
                let mut pose = Pose::default();
                crate::acts::gesture::pose("dabble", &mut pose, 1.05 + n as f32 / 30.0, side);
                let (out, who) = shot(&mut rig, &pose, 200.0, (w, w));
                let nape = rig.fronts(w, w, |m, at, _| [m == SKIN && at.z < 0.0 && (0.7..1.5).contains(&at.y), false, false].map(|b| b as u8 as f32));
                // Darker than the plumage to both sides of it.
                let line = |k: usize| [k - 4, k + 4].into_iter().all(|s| who[s] == SKIN + 1 && light(&out[k]) + 70 < light(&out[s]));
                (0..nape.len()).filter(|k| nape[*k][0] == 255 && line(*k)).count()
            }).collect();
            let jump = all.windows(2).map(|n| n[0].abs_diff(n[1])).max().unwrap();
            assert!(jump < 40, "{jump} pixels of it come and go: {all:?}");
        }
    }

    /// A foot that is lifted comes out in front of the belly, and nothing but the foot: its leg still grows out of the belly, so nobody
    /// sees how that ends, and the foot hangs on it, from wherever we look.
    #[test]
    fn a_lifted_foot_hangs_on_its_leg() {
        let (mut rig, (w, h), mut bad) = (Rig::new(), (340, 300), vec![]);
        for (yaw, i) in [-1.2, -0.6, 0.0, 0.6, 1.2].into_iter().flat_map(|y| [(y, 0), (y, 1)]) {
            for (lift, ahead, pitch) in [(0.05, 0.0, 0.0), (0.10, 0.10, 0.40), (0.17, -0.02, -0.30), (0.20, 0.10, 0.55), (0.24, 0.0, 0.0), (0.30, -1.0, -0.90)] {
                let mut pose = Pose { yaw, ..Pose::default() };
                pose.foot[i] = crate::pose::Foot { at: Vec3::new(0.0, lift, ahead), pitch, ..Default::default() };
                shot(&mut rig, &pose, 100.0, (w, h));
                let own = Part::FootL as u8 + i as u8;
                let root = rig.fronts(w, h, |m, at, _| [(m == own && buried(Part::FootL, at)) as u8 as f32; 3]).iter().filter(|c| c[0] > 127).count();
                let hangs = rig.hangs(w, h, i);
                if root > 0 || !hangs {
                    bad.push(format!("foot {i}, turned by {yaw}, lifted by {lift}, {ahead} ahead: {root} pixels of the root of its leg; it hangs on the belly: {hangs}"));
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// The top of a lifted foot is round, from wherever we look: no thin tip of its leg sticks out of the belly beside it.
    #[test]
    fn a_lifted_foot_is_round_on_top() {
        let (mut rig, (w, h), mut bad) = (Rig::new(), (680usize, 600usize), vec![]);
        // (A pen that is so thick does not get into a tip.)
        const PEN: isize = 5;
        let pen: Vec<isize> = (-PEN..=PEN).flat_map(|y| (-PEN..=PEN).map(move |x| (x, y))).filter(|(x, y)| x * x + y * y <= PEN * PEN).map(|(x, y)| y * w as isize + x).collect();
        // (The one beyond the belly looks out from behind that, and ends where that begins.)
        for (yaw, i) in [(-1.2, 0), (-0.95, 0), (-0.75, 0), (-0.5, 0), (0.0, 0), (0.0, 1), (0.5, 1), (0.75, 1), (0.95, 1), (1.2, 1)] {
            for much in [0.4, 0.55, 0.7, 0.85, 1.0] {
                let mut pose = Pose { yaw, ..Pose::default() };
                pose.foot[i] = crate::pose::Foot { at: Vec3::new(0.0, 0.20, 0.06) * much, pitch: -0.35 * much, ..Default::default() };
                shot(&mut rig, &pose, 200.0, (w, h));
                let own = Part::FootL as u8 + i as u8;
                let who = rig.fronts(w, h, |m, _, _| [m == own, m == SKIN, false].map(|b| b as u8 as f32));
                let mine = |k: isize| who.get(k as usize).is_some_and(|c| c[0] > 127);
                let mut drawn = vec![false; w * h];
                (0..drawn.len() as isize).filter(|k| pen.iter().all(|d| mine(k + d))).for_each(|k| pen.iter().for_each(|d| drawn[(k + d) as usize] = true));
                // (Its toes are thin where they look out from behind the other foot: only what lies at the belly counts.)
                let thin = (0..drawn.len()).filter(|k| mine(*k as isize) && !drawn[*k] && pen.iter().any(|d| who.get((*k as isize + d) as usize).is_some_and(|c| c[1] > 127))).count();
                if thin > 30 {
                    bad.push(format!("foot {i}, turned by {yaw}, {much} of the way up: {thin} pixels of it are thin"));
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// Lifted before the belly, a foot shows us its round top: that is an arc, and not cut off straight where its leg goes into the belly.
    #[test]
    fn the_belly_does_not_cut_off_a_foot() {
        let (mut rig, (w, h), mut bad) = (Rig::new(), (680usize, 600usize), vec![]);
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            for (up, pitch) in [(0.14, -0.47), (0.15, -0.50), (0.17, -0.55), (0.20, -0.60)] {
                for roll in [0.0, -0.05 * m] {
                    let mut pose = Pose { roll, ..Pose::default() };
                    pose.foot[i] = crate::pose::Foot { at: Vec3::Y * up, pitch, ..Default::default() };
                    let (_, who) = shot(&mut rig, &pose, 200.0, (w, h));
                    // The upper edge of it, column by column, and there its highest spot.
                    let own = (Part::FootL as usize + i) as u8 + 1;
                    let edge: Vec<Option<f32>> = (0..w).map(|x| (0..h - 6).find(|y| (0..6).all(|k| who[(y + k) * w + x] == own)).map(|y| y as f32)).collect();
                    let top = (0..w).filter(|x| edge[*x].is_some()).min_by(|a, b| edge[*a].partial_cmp(&edge[*b]).unwrap()).unwrap();
                    // How far the middle of nine hundredths of a duck unit is above the line from one end of them to the other, where that is
                    // least: 0.020 on a ball as thick as a foot is there, 0 on a straight edge.
                    let arc = |x: usize| Some((edge[x - 9]? + edge[x + 9]?) * 0.5 - edge[x]?);
                    let flat = (top - 8..=top + 8).filter_map(arc).fold(f32::MAX, f32::min) / 200.0;
                    if flat < 0.0035 {
                        bad.push(format!("foot {i}, {up} up, rolled by {roll}: its top is an arc of {flat:.3}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// It stretches a leg out behind it: the line around its belly runs before that, and nothing of it lies on the belly.
    #[test]
    fn a_leg_that_is_stretched_comes_out_under_the_belly() {
        let (mut rig, (w, h), mut bad) = (Rig::new(), (680, 600), vec![]);
        let skin: Rc<[u32]> = (0..).zip(&rig.mats).filter(|(_, m)| **m == SKIN).map(|(t, _)| t).collect();
        for (side, i) in [(1.0, 0), (-1.0, 1)] {
            for n in 0..45 {
                let (mut pose, t) = (Pose::default(), n as f32 * 0.1);
                crate::acts::gesture::pose("legwing", &mut pose, t, side);
                if pose.foot[i].at.y < 0.02 {
                    continue;
                }
                let (_, who) = shot(&mut rig, &pose, 200.0, (w, h));
                rig.seen = Some(skin.clone());
                let belly = rig.fronts(w, h, |_, _, _| [1.0; 3]);
                let before = (0..who.len()).filter(|k| who[*k] == (Part::FootL as usize + i) as u8 + 1 && belly[*k][0] > 127).count();
                if before > 10 {
                    bad.push(format!("foot {i}, {t:.1} s: {before} pixels of it lie on the belly"));
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// On one leg it has pulled the other foot up under the edge of its belly: there is air under that one, and the belly before it.
    #[test]
    fn on_one_leg_the_other_foot_is_under_its_belly() {
        let (mut rig, (w, h)) = (Rig::new(), (340, 300));
        let skin: Rc<[u32]> = (0..).zip(&rig.mats).filter(|(_, m)| **m == SKIN).map(|(t, _)| t).collect();
        for (side, i) in [(1.0, 0), (-1.0, 1)] {
            let mut pose = Pose::default();
            crate::acts::gesture::pose("oneleg", &mut pose, 1.2, side);
            let (_, who) = shot(&mut rig, &pose, 100.0, (w, h));
            let up = rig.sole(1 - i).y - rig.sole(i).y;
            rig.seen = Some(skin.clone());
            let belly = rig.fronts(w, h, |_, _, _| [1.0; 3]);
            let own = |k: &usize| who[*k] == (Part::FootL as usize + i) as u8 + 1;
            let (seen, before) = ((0..who.len()).filter(own).count(), (0..who.len()).filter(own).filter(|k| belly[*k][0] > 127).count());
            assert!(up > 8.0 && seen > 200 && before == 0, "foot {i} is {up:.1} pixels up; {before} of the {seen} pixels that are seen of it lie on the belly");
        }
    }

    /// As long as its feet are on the ground its legs are stiff: whoever just stands there looks as if they had no bones.
    #[test]
    fn a_leg_bends_only_under_the_belly() {
        for (at, pitch, yaw) in [(Vec3::ZERO, 0.0, 0.0), (Vec3::new(0.1, 0.0, 0.4), 0.7, 0.9), (Vec3::new(-0.05, -0.1, -0.3), -0.4, 2.4)] {
            let pose = Pose { yaw, foot: [crate::pose::Foot { at, pitch, ..Default::default() }; 2], ..Pose::default() };
            let f = Frame::of(&pose, None);
            for part in [Part::FootL, Part::FootR] {
                assert!([0.0, 1.0].into_iter().all(|h| Some(f.bone(&pose, part, h)) == f.limb(&pose, part)), "{part:?} at {at}, turned by {yaw}");
            }
        }
    }

    /// However small the duck is drawn, its curl has a line all around, down to where it grows out of the head.
    #[test]
    fn a_tiny_duck_has_a_line_around_its_curl() {
        let (mut rig, size) = (Rig::new(), (400, 460));
        for unit in [74.0, 100.0, 134.0, 200.0] {
            for small in [0.34, 0.45, 0.60, 0.85] {
                for squash in [0.90, 0.98, 1.04, 1.12] {
                    let pose = Pose { size: small, squash, ..Pose::default() };
                    let (out, _) = shot(&mut rig, &pose, unit, size);
                    let who = rig.fronts(size.0, size.1, |m, at, _| [m == TUFT, m == SKIN && at.y > look::NECK.y, false].map(|b| b as u8 as f32));
                    let (mut rows, mut bare) = (0, 0);
                    for y in 0..size.1 {
                        let row = &who[y * size.0..][..size.0];
                        let Some(x) = row.iter().position(|c| c[0] > 127) else { continue };
                        if row.iter().any(|c| c[1] == 255) { continue }
                        rows += 1;
                        bare += !(x - 2..=x + 1).any(|x| light(&out[y * size.0 + x]) < 660) as u32;
                    }
                    assert!(rows > 3 && bare <= 1, "at {unit} pixels, {small} of its size, squashed by {squash}: {bare} of {rows} rows of its curl have no line");
                }
            }
        }
    }

    /// The duck is made with shapes that are remembered on a lattice. It must not show.
    #[test]
    fn quick_shade_is_the_right_shade() {
        let rig = Rig::new();
        let of = |part: Part| &rig.parts[part as usize].mesh.pos[..];
        let spots: Vec<Vec3> = rig.parts.iter().flat_map(|b| b.mesh.pos.clone()).collect();
        let shade = Shade::new(&spots, [of(Part::BeakTop), of(Part::WingL), of(Part::FootL)]);
        let slow = |p: Vec3| { let p = half(p); Shade::nearest(p, look::skin(p), [look::beak_top(p), look::wing(p), look::foot(p)]) };
        let (mut sum, mut worst, mut n) = (0.0, 0.0, 0.0);
        for b in &rig.parts {
            for (p, d) in b.mesh.pos.iter().zip(&b.mesh.nrm).step_by(7) {
                let off = (shade.at(*p, *d) - Shade::sum(&slow, *p, *d)).abs();
                (sum, worst, n) = (sum + off, f32::max(worst, off), n + 1.0);
            }
        }
        assert!(sum / n < 0.001 && worst < 0.03, "mean {} worst {worst}", sum / n);
    }

    #[test]
    fn blush_fades_as_it_should() {
        for i in 0..100 {
            let x = i as f32 * 0.1;
            assert!((fade(x) - (-x).exp()).abs() < 0.0012, "{x}");
        }
    }
}
