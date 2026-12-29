//! The little wooden cart: a honey-coloured board on four wheels, a mint bar to hold on to, and behind it a rod with a mint ball for
//! whoever pushes. Its own axes: the middle of the ground under it is the origin, forward is +x, up is +y.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::{bump, lerp, smooth};
use glam::{vec3, Affine3A, Quat, Vec3};
use std::f32::consts::PI;

const HONEY: u32 = 0xE8B768;
const DARK: u32 = 0xB9814A;
const MINT: u32 = 0x9BDCC4;
const CREAM: u32 = 0xFFF3DC;
/// How large its wheels are, how high one sits on its board, and where the ball is.
const WHEEL: f32 = 0.17;
pub const SEAT: f32 = 0.33;
pub const BALL: Vec3 = vec3(-1.10, 1.30, 0.0);
/// From here the rod goes up.
const ROOT: Vec3 = vec3(-0.55, 0.34, 0.0);
const BAR: Vec3 = vec3(0.67, 0.98, 0.0);
/// So far before the duck it stands until that gets on; and so far it is turned to us from the way it goes.
pub const LANE: f32 = 1.0;
pub const FACES: f32 = 0.50;

/// Which way it is turned to go there (1: to the right of the picture). In between it looks at us.
pub fn turn(dir: f32) -> f32 {
    if dir > 0.0 { -FACES } else { FACES - PI }
}

/// Where it is and how it stands.
#[derive(Clone, Copy, Debug)]
pub struct Cart {
    pub at: Vec3,
    pub turn: f32,
    /// Its nose down (less than 0) or up; and leaning to its side.
    pub tip: f32,
    pub lean: f32,
    pub size: f32,
    /// So far it has rolled.
    pub gone: f32,
    /// The rod gives by so much; and how large its ball is.
    pub bend: f32,
    pub ball: f32,
}
impl Cart {
    pub fn new(dir: f32) -> Cart {
        Cart { at: Vec3::Z * LANE, turn: turn(dir), tip: 0.0, lean: 0.0, size: 1.0, gone: 0.0, bend: 0.0, ball: 1.0 }
    }
    /// It comes from behind the duck, round that side of it. `k`: 0 to 1.
    #[optimize(size)]
    pub fn comes(dir: f32, k: f32) -> Cart {
        let e = smooth(0.0, 1.0, k);
        let at = vec3(0.0, 0.1, -1.0) * (1.0 - e) * (1.0 - e) + vec3(-2.1 * dir, 0.0, 0.4) * 2.0 * e * (1.0 - e) + Vec3::Z * LANE * e * e;
        Cart { at, size: if k > 0.0 { lerp(0.25, 1.0, smooth(0.0, 0.7, e)) } else { 0.0 }, turn: turn(dir) + 1.2 * dir * (1.0 - e), gone: 2.0 * e, tip: 0.10 * bump(k), ..Cart::new(dir) }
    }
    pub fn place(&self) -> Affine3A {
        Affine3A::from_translation(self.at) * Affine3A::from_rotation_y(self.turn) * Affine3A::from_rotation_z(self.tip) * Affine3A::from_rotation_x(self.lean) * Affine3A::from_scale(Vec3::splat(self.size))
    }
    fn rod(&self) -> Affine3A {
        // (It gives the more the higher up it is.)
        let mut m = Affine3A::IDENTITY;
        m.matrix3.y_axis.x = self.bend;
        m.translation.x = -self.bend * ROOT.y;
        m
    }
    pub fn ball(&self) -> Vec3 {
        (self.place() * self.rod()).transform_point3(BALL)
    }
    /// Where a wing holds on to it. 0: the one on the right of the picture when the duck looks at us.
    pub fn grip(&self, i: usize) -> Vec3 {
        self.place().transform_point3(BAR + vec3(-0.02, 0.05, [-0.40, 0.40][i]))
    }
}

struct Piece(Mesh, Line);
impl Piece {
    fn new(m: Mesh) -> Piece {
        let line = Line::around(&[&m]);
        Piece(m, line)
    }
    fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.0, place, Paint::SATIN, cam);
        self.1.draw(rig, place, Vec3::ONE, cam);
    }
}

/// What it is made of. That is made once.
pub struct Wood {
    board: Piece,
    bar: Piece,
    rod: Piece,
    ball: Piece,
    wheel: Piece,
}
impl Wood {
    #[optimize(size)]
    pub fn new() -> Wood {
        let (honey, dark, mint, cream) = (hex(HONEY), hex(DARK), hex(MINT), hex(CREAM));
        let block = |p: Vec3, half: Vec3, r: f32| {
            let q = p.abs() - half + Vec3::splat(r);
            q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
        };
        // (Two darker stripes run along it.)
        let board = Mesh::carve(&|p| block(p, vec3(0.62, 0.10, 0.34), 0.085), Vec3::ZERO, vec3(0.62, 0.12, 0.34), 13, 0.05, &|p, n| {
            if n.y > 0.7 && ((p.z.abs() - 0.17).abs() < 0.03) { dark.lerp(honey, 0.35) } else { honey }
        });
        let mut board = board;
        board.pos.iter_mut().for_each(|p| p.y += 0.29);
        let post = [vec3(0.52, 0.34, 0.0), vec3(0.58, 0.58, 0.0), vec3(0.64, 0.80, 0.0), BAR];
        let mut bar = Mesh::tube(&post, &|_| 0.045, 8, &|_| honey);
        let across: Vec<Vec3> = [-0.50, -0.46, -0.28, -0.26, 0.0, 0.26, 0.28, 0.46, 0.50].map(|z: f32| BAR + vec3(-0.10 * z * z, 0.0, z)).to_vec();
        bar.append(&Mesh::tube(&across, &|t| if (t - 0.5).abs() > 0.45 { 0.045 } else if (t - 0.5).abs() > 0.2 { 0.066 } else { 0.044 }, 9, &|t| if (t - 0.5).abs() > 0.2 { mint } else { honey }));
        let rod: Vec<Vec3> = (0..=8).map(|i| {
            let k = i as f32 / 8.0;
            ROOT.lerp(BALL, k) + Vec3::X * -0.13 * bump(k)
        }).collect();
        let rod = Mesh::tube(&rod, &|_| 0.036, 8, &|_| dark.lerp(honey, 0.5));
        let ball = Mesh::carve(&|p| p.length() - 0.14, Vec3::ZERO, Vec3::splat(0.14), 7, 0.02, &|_, _| mint);
        // A wheel stands across: one sees its round side, a cream hub and one dot on that, so that one sees it turn.
        let disc = |at: Vec3, r: f32, deep: f32, n: usize, colour: Vec3| {
            let soft = deep.min(0.045);
            let mut m = Mesh::carve(&|p| {
                let q = glam::vec2(p.truncate().length() - r + soft, p.z.abs() - deep + soft);
                q.max(glam::Vec2::ZERO).length() + q.max_element().min(0.0) - soft
            }, Vec3::ZERO, vec3(r, r, deep), n, 0.02, &|_, _| colour);
            m.pos.iter_mut().for_each(|p| *p += at);
            m
        };
        let mut wheel = disc(Vec3::ZERO, WHEEL, 0.065, 8, dark);
        wheel.append(&disc(Vec3::ZERO, 0.098, 0.082, 6, cream));
        wheel.append(&disc(vec3(0.052, 0.0, 0.0), 0.026, 0.092, 3, mint));
        Wood { board: Piece::new(board), bar: Piece::new(bar), rod: Piece::new(rod), ball: Piece::new(ball), wheel: Piece::new(wheel) }
    }
    #[optimize(size)]
    pub fn draw(&self, cart: &Cart, rig: &mut Rig, cam: &Cam) {
        if cart.size < 0.03 {
            return;
        }
        let place = cart.place();
        self.board.draw(rig, &place, cam);
        self.bar.draw(rig, &place, cam);
        let rod = place * cart.rod();
        self.rod.draw(rig, &rod, cam);
        self.ball.draw(rig, &(rod * Affine3A::from_scale_rotation_translation(Vec3::splat(cart.ball), Quat::IDENTITY, BALL)), cam);
        for (i, (x, z)) in [(0.40, 0.35), (0.40, -0.35), (-0.40, 0.35), (-0.40, -0.35)].into_iter().enumerate() {
            let roll = Affine3A::from_rotation_z(-cart.gone / WHEEL + i as f32 * 1.3);
            self.wheel.draw(rig, &(place * Affine3A::from_translation(vec3(x, WHEEL, z)) * roll), cam);
        }
    }
}

/// Somebody's pointer, sitting on something: its tip is at the origin, it hangs down from there.
#[optimize(size)]
pub fn pointer(rig: &mut Rig, at: Vec3, lean: f32, size: f32, cam: &Cam) {
    const ROUND: [(f32, f32); 7] = [(0.0, 0.0), (0.0, -0.84), (0.19, -0.66), (0.31, -0.95), (0.45, -0.89), (0.33, -0.61), (0.60, -0.60)];
    let mut m = Mesh::default();
    for (x, y) in ROUND {
        m.pos.push(vec3(x, y, 0.0));
        m.nrm.push(Vec3::Z);
        m.col.push(Vec3::ONE);
    }
    m.idx = vec![0, 1, 2, 0, 2, 5, 0, 5, 6, 2, 3, 4, 2, 4, 5];
    let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(lean), at);
    rig.add(&m, &place, Paint { glow: 0.5, ..Paint::GENTLE }, cam);
    let edge = m.pos.iter().map(|p| [*p, p.lerp(vec3(0.17, -0.42, 0.0), 0.4)]);
    Line::default().along(edge, Vec3::splat(0.25)).draw(rig, &place, Vec3::ONE, cam);
}
