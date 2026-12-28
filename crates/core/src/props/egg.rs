//! The egg it hatches from, and its two halves.
//!
//! One surface, cut along a jagged line all round: closed, the halves fit so well that no seam shows. The shell is thick
//! enough for its broken edge to be seen. Outside it has the pale blue-green that ducks' eggs have, so that a white duck
//! can be told from it; inside it is as pale as cream.
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::util::{lerp, part, smooth, Rng};
use glam::{Affine3A, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::{PI, TAU};

/// Height; where it is widest and how wide it is there (half); how thick its shell is; the crack all round.
pub const HIGH: f32 = 1.5;
pub const WAIST: f32 = 0.63;
pub const WIDE: f32 = 0.62;
pub const THICK: f32 = 0.036;
pub const RIM: f32 = 0.80;
/// The outside, from its top down to where it stands: deeper there, for the warm shade takes the blue out of it.
const SHELL: [u32; 2] = [0xCDEAE6, 0x95CCD2];
/// Speckles; cracks; the inside, and the broken edge.
const SPECK: [u32; 2] = [0xB59A78, 0x94795A];
const CRACK: u32 = 0x5C4A3E;
const INSIDE: u32 = 0xFFF7E6;
const BROKEN: u32 = 0xFFFDF6;
/// How wide the small cracks are.
const TWIG: f32 = 0.016;
/// Where the lower half comes apart when it has become too narrow: in front, and behind.
const SPLIT: [f32; 2] = [0.10, PI + 0.10];

/// `place`: from its own axes (y up, origin on the ground under it, about 1.5 high) to the stage. `cracks` 0 to 1: a
/// fine line, then a zigzag all round.
pub fn whole(rig: &mut Rig, place: &Affine3A, cracks: f32, cam: &Cam) {
    let gap = 0.03 * smooth(0.86, 1.0, cracks);
    ajar(rig, place, &Affine3A::from_translation(Vec3::Y * gap), cracks, cam);
    if gap > 0.0 {
        with(|k| rig.add(&k.dark, place, Paint::SOFT, cam));
    }
}

/// The same with its upper half moved by `lid` from where it fits.
pub fn ajar(rig: &mut Rig, place: &Affine3A, lid: &Affine3A, cracks: f32, cam: &Cam) {
    let (first, round) = (smooth(0.0, 0.30, cracks), part(0.34, 0.86, cracks));
    let top = *place * *lid * Affine3A::from_translation(Vec3::Y * RIM);
    with(|k| {
        k.cup.draw(rig, place, cam);
        k.cap.draw(rig, &top, cam);
        if first <= 0.0 {
            return;
        }
        // The first line comes at once, its side branches with the big crack.
        let (mut low, mut high) = (Mesh::default(), Mesh::default());
        for (i, (up, line)) in k.twigs.iter().enumerate() {
            let much = if i == 0 { first } else { smooth(0.1 * i as f32, 0.3 + 0.1 * i as f32, round) };
            ribbon(if *up { &mut high } else { &mut low }, line, much, TWIG);
        }
        for way in &k.ring {
            ribbon(&mut low, way, (0.10 * first).max(round), 0.018);
        }
        high.pos.iter_mut().for_each(|p| p.y -= RIM);
        rig.add(&low, place, Paint::SOFT, cam);
        rig.add(&high, &top, Paint::SOFT, cam);
    });
}

/// The upper half alone; origin in the middle of its rim. It fits on the duck's head like a hat.
pub fn cap(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    with(|k| {
        k.cap.draw(rig, place, cam);
        rig.add(&k.scars[0], place, Paint::SOFT, cam);
    });
}

/// The lower half alone, standing; origin on the ground under it.
pub fn cup(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    with(|k| {
        k.cup.draw(rig, place, cam);
        rig.add(&k.scars[1], place, Paint::SOFT, cam);
    });
}

/// The lower half broken in two (0: the piece on the right of the picture); origin as for the whole of it.
pub fn half(i: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    with(|k| k.half[i].draw(rig, place, cam));
}

/// A splinter of it, one of `CHIPS`; about 0.2 wide, origin in its middle.
pub fn chip(i: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    with(|k| rig.add(&k.chips[i % CHIPS], place, Paint::SATIN, cam));
}
pub const CHIPS: usize = 4;

/// Points of the outside of the cap, or of a half of the cup, in their own axes: what they lie and roll on.
pub fn hull(half: Option<usize>) -> Vec<Vec3> {
    with(|k| half.map_or(&k.cap, |i| &k.half[i]).out.pos.iter().step_by(5).copied().collect())
}

/// Is a spot (from the middle of its foot, y up) on the standing egg?
pub fn holds(at: Vec2) -> bool {
    (-0.05..HIGH + 0.05).contains(&at.y) && at.x.abs() < 0.05 + spot(PI * 0.5, up_at(at.y)).0.x
}

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// "": whole, the cracks growing; "0.3": with so many cracks; "cap", "cup", "parts": the pieces.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let with = with.to_string();
    Box::new(move |rig, cam, t| {
        let at = |x: f32, y: f32, tip: f32| Affine3A::from_translation(Vec3::new(x, y, 0.0)) * Affine3A::from_rotation_x(tip) * Affine3A::from_rotation_y(t * 0.8);
        match with.as_str() {
            "cap" => cap(rig, &at(0.0, 0.5, -0.5), cam),
            "cup" => cup(rig, &at(0.0, 0.2, 0.5), cam),
            "parts" => {
                cap(rig, &at(-1.6, 0.3, -0.4), cam);
                cup(rig, &at(0.0, 0.0, 0.3), cam);
                half(0, rig, &at(1.75, 0.0, 0.0), cam);
                half(1, rig, &at(1.25, 0.0, 0.0), cam);
            }
            n => whole(rig, &at(0.0, 0.0, 0.0), n.parse().unwrap_or((t * 0.2).fract() * 1.1), cam),
        }
    })
}

/// One piece of the shell.
struct Piece {
    out: Mesh,
    spots: Mesh,
    /// The inside, and the broken edge.
    inn: Mesh,
}

impl Piece {
    fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.out, place, Paint::SATIN, cam);
        rig.add(&self.spots, place, Paint::SATIN, cam);
        rig.add(&self.inn, place, Paint::SOFT, cam);
    }
    fn moved(mut self, by: Vec3) -> Self {
        for m in [&mut self.out, &mut self.spots, &mut self.inn] {
            m.pos.iter_mut().for_each(|p| *p += by);
        }
        self
    }
}

/// A line on the shell: (turn around it from the front to the right, way up from the foot 0 to the top PI).
type Line = Vec<Vec2>;

struct Clay {
    cap: Piece,
    cup: Piece,
    half: [Piece; 2],
    dark: Mesh,
    ring: [Line; 2],
    /// Cracks that lead away from the ring: is it on the upper half, and the way.
    twigs: Vec<(bool, Line)>,
    /// The same as they stay on the cap and on the cup.
    scars: [Mesh; 2],
    chips: [Mesh; CHIPS],
}

thread_local! {
    static CLAY: OnceCell<Clay> = const { OnceCell::new() };
}

/// The meshes are made once, when the egg is first seen: on most days nobody needs them.
fn with<R>(f: impl FnOnce(&Clay) -> R) -> R {
    CLAY.with(|k| f(k.get_or_init(Clay::new)))
}

/// A spot of the outside, and the way it faces.
fn spot(turn: f32, up: f32) -> (Vec3, Vec3) {
    let ring = |a: f32| {
        let c = -a.cos();
        // Below as round as a ball, above longer, and a little slimmer than an ellipse.
        let y = WAIST + c * if c < 0.0 { WAIST } else { HIGH - WAIST };
        Vec2::new(WIDE * a.sin() * (1.0 - 0.075 * c.max(0.0).powi(2)), y)
    };
    let (p, d) = (ring(up), ring(up + 0.004) - ring(up - 0.004));
    let (s, c) = turn.sin_cos();
    (Vec3::new(p.x * s, p.y, p.x * c), Vec3::new(d.y * s, -d.x, d.y * c).normalize())
}

fn up_at(y: f32) -> f32 {
    let c = if y < WAIST { (y - WAIST) / WAIST } else { (y - WAIST) / (HIGH - WAIST) };
    (-c).clamp(-1.0, 1.0).acos()
}

fn between(a: Vec2, b: Vec2, n: usize) -> impl Iterator<Item = Vec2> {
    (0..n).map(move |i| a.lerp(b, i as f32 / n as f32))
}

impl Clay {
    fn new() -> Self {
        let mut r = Rng::new(41);
        // Corners of the jagged line: long teeth and short ones.
        let n = 22;
        let corner: Line = (0..n)
            .map(|i| {
                let turn = (i as f32 + r.range(-0.26, 0.26)) / n as f32 * TAU;
                let y = RIM + 0.022 * (turn + 1.0).sin() + r.range(0.040, 0.092) * if i % 2 == 0 { 1.0 } else { -1.0 };
                Vec2::new(turn, up_at(y))
            })
            .collect();
        let mut edge: Line = Vec::new();
        for i in 0..n {
            let (a, mut b) = (corner[i], corner[(i + 1) % n]);
            if i + 1 == n {
                b.x += TAU;
            }
            edge.extend(between(a, b, 3));
        }
        let at = |turn: f32| {
            let q = (turn - edge[0].x).rem_euclid(TAU) + edge[0].x;
            let i = edge.partition_point(|e| e.x <= q).max(1) - 1;
            let (a, mut b) = (edge[i], edge[(i + 1) % edge.len()]);
            if b.x < a.x {
                b.x += TAU;
            }
            Vec2::new(turn, lerp(a.y, b.y, part(a.x, b.x, q)))
        };
        let spots = speckles(&mut r, &|q| {
            let near = |a: f32, b: f32| (a - b + PI).rem_euclid(TAU) - PI;
            let side = SPLIT.iter().map(|s| near(q.x, *s).abs() * q.y.sin() * WIDE).fold(9.0, f32::min);
            (((q.y - at(q.x).y) * 0.8).abs()).min(if q.y < up_at(RIM) { side - 0.05 } else { 9.0 })
        });
        let mut closed = edge.clone();
        closed.push(edge[0] + Vec2::X * TAU);
        let cap = piece(&closed, PI, true, &spots).moved(Vec3::Y * -RIM);
        let cup = piece(&closed, 0.0, true, &spots);
        let half = [0, 1].map(|i| {
            let (a, b) = if i == 0 { (SPLIT[0], SPLIT[1]) } else { (SPLIT[1], SPLIT[0] + TAU) };
            let mut e = vec![at(a)];
            e.extend((-1..2).flat_map(|k| edge.iter().map(move |q| *q + Vec2::X * TAU * k as f32)).filter(|q| q.x > a + 0.01 && q.x < b - 0.01));
            e.push(at(b));
            piece(&e, 0.0, false, &spots)
        });
        // The cracks run along the same line, both ways from a spot in front, and a little beyond.
        let from = 0.28;
        let start = at(from);
        let way = |s: f32| {
            let mut l = vec![start];
            let mut q: Line = (-1..2).flat_map(|k| edge.iter().map(move |q| *q + Vec2::X * TAU * k as f32)).filter(|q| (q.x - from) * s > 0.0 && (q.x - from).abs() < PI).collect();
            q.sort_by(|a, b| (a.x * s).total_cmp(&(b.x * s)));
            l.extend(q);
            l.push(at(from + s * PI));
            l
        };
        let ring = [way(1.0), way(-1.0)];
        let twig = |t: f32, to: &[(f32, f32)]| {
            let mut l = vec![at(t)];
            l.extend(to.iter().map(|q| Vec2::new(t + q.0, up_at(RIM + q.1))));
            (to[0].1 > 0.0, l)
        };
        let twigs = vec![
            twig(from, &[(0.10, 0.10), (0.02, 0.19), (0.13, 0.27), (0.09, 0.36)]),
            twig(-0.42, &[(-0.08, -0.12), (0.03, -0.20), (-0.04, -0.28)]),
            twig(-0.78, &[(0.05, 0.15), (-0.05, 0.23)]),
            twig(0.92, &[(0.08, -0.13), (-0.02, -0.22)]),
            twig(2.6, &[(-0.10, 0.12), (0.0, 0.22)]),
        ];
        let mut dark = Mesh::default();
        surface(&mut dark, &between(Vec2::ZERO, Vec2::X * TAU, 24).chain([Vec2::X * TAU]).collect::<Line>(), PI, 14, -THICK * 1.4, &|_, _| hex(0x4E3222));
        let mut scars = [Mesh::default(), Mesh::default()];
        for (up, line) in &twigs {
            ribbon(&mut scars[!up as usize], line, 1.0, TWIG);
        }
        scars[0].pos.iter_mut().for_each(|p| p.y -= RIM);
        let chips = std::array::from_fn(|i| splinter(&mut r, 3 + i % 2));
        Clay { cap, cup, half, dark, ring, twigs, scars, chips }
    }
}

/// The shell from a line (going round to the right) up or down to a pole, `sink` deep under the outside.
fn surface(m: &mut Mesh, line: &Line, pole: f32, rows: usize, sink: f32, colour: &dyn Fn(Vec3, f32) -> Vec3) {
    let (base, w) = (m.pos.len() as u32, line.len() as u32);
    for j in 0..=rows {
        // Closer together near the edge.
        let v = (j as f32 / rows as f32).powf(1.15);
        for q in line {
            let (p, n) = spot(q.x, lerp(q.y, pole, v));
            m.pos.push(p + n * sink);
            m.nrm.push(if sink < -THICK * 0.5 && sink > -THICK * 1.2 { -n } else { n });
            m.col.push(colour(p, v));
        }
    }
    let flip = (pole > 1.0) == (sink < -THICK * 0.5 && sink > -THICK * 1.2);
    for j in 0..rows as u32 {
        for i in 0..w - 1 {
            let (a, b) = (base + j * w + i, base + j * w + i + 1);
            let (c, d) = (a + w, b + w);
            m.idx.extend(if flip { [a, c, b, b, c, d] } else { [a, b, c, b, d, c] });
        }
    }
}

/// The broken edge between outside and inside, face by face, so that it stays sharp. `to`: roughly where it faces.
fn brink(m: &mut Mesh, line: &[(Vec3, Vec3)], to: &dyn Fn(Vec3) -> Vec3) {
    let c = hex(BROKEN);
    for w in line.windows(2) {
        let [(a, x), (b, y)] = [w[0], w[1]];
        let mut n = (b - a).cross(x - a).normalize_or_zero();
        let flip = n.dot(to((a + b) * 0.5)) < 0.0;
        if flip {
            n = -n;
        }
        let base = m.pos.len() as u32;
        m.pos.extend([a, b, x, y]);
        m.nrm.extend([n; 4]);
        m.col.extend([c, c, c * 0.93, c * 0.93]);
        m.idx.extend(if flip { [0, 2, 1, 1, 2, 3] } else { [0, 1, 2, 1, 3, 2] }.map(|i| base + i));
    }
}

fn piece(line: &Line, pole: f32, ring: bool, spots: &[(Vec2, Mesh)]) -> Piece {
    let (mut out, mut inn, mut dots) = (Mesh::default(), Mesh::default(), Mesh::default());
    let rows = 13;
    surface(&mut out, line, pole, rows, 0.0, &|p, _| hex(SHELL[0]).lerp(hex(SHELL[1]), smooth(1.25, 0.05, p.y)));
    // It is darker down inside.
    surface(&mut inn, line, pole, rows, -THICK, &|_, v| shaded(hex(INSIDE), lerp(0.95, 0.42, smooth(0.0, 0.9, v))));
    let pair = |turn: f32, up: f32| {
        let (p, n) = spot(turn, up);
        (p, p - n * THICK)
    };
    let down = if pole > 1.0 { -Vec3::Y } else { Vec3::Y };
    brink(&mut inn, &line.iter().map(|q| pair(q.x, q.y)).collect::<Vec<_>>(), &|_| down);
    let (a, b) = (line[0], line[line.len() - 1]);
    if !ring {
        for (q, s) in [(a, -1.0), (b, 1.0)] {
            let side = Vec3::new(q.x.cos(), 0.0, -q.x.sin()) * s;
            brink(&mut inn, &(0..=rows).map(|j| pair(q.x, lerp(q.y, pole, j as f32 / rows as f32))).collect::<Vec<_>>(), &|_| side);
        }
    }
    let up = pole > 1.0;
    for (q, m) in spots {
        let x = (q.x - a.x).rem_euclid(TAU) + a.x;
        if x < b.x && (q.y > up_at(RIM)) == up {
            dots.append(m);
        }
    }
    Piece { out, spots: dots, inn }
}

/// A small plate of shell with `n` corners.
fn splinter(r: &mut Rng, n: usize) -> Mesh {
    let rim: Vec<Vec3> = (0..n).map(|i| {
        let (s, c) = ((i as f32 + r.range(-0.25, 0.25)) / n as f32 * TAU).sin_cos();
        Vec3::new(s, 0.0, c) * r.range(0.075, 0.115)
    }).collect();
    let mut m = Mesh::default();
    let mut face = |a: Vec3, b: Vec3, c: Vec3, colour: Vec3| {
        let base = m.pos.len() as u32;
        m.pos.extend([a, b, c]);
        m.nrm.extend([(b - a).cross(c - a).normalize_or_zero(); 3]);
        m.col.extend([colour; 3]);
        m.idx.extend([base, base + 1, base + 2]);
    };
    let h = Vec3::Y * THICK * 0.5;
    for i in 0..n {
        let (a, b) = (rim[i], rim[(i + 1) % n]);
        // Bulging a little outside, hollow inside. The colours are strong, so that they show on a white wallpaper.
        face(a + h, b + h, h * 1.6, hex(SHELL[1]));
        face(b - h, a - h, -h * 0.4, hex(0xF6DFBC));
        face(a - h, b - h, b + h, hex(BROKEN));
        face(a - h, b + h, a + h, hex(BROKEN));
    }
    m
}

/// Olive brown speckles, scattered evenly but not too evenly. `free`: how far a spot is from the next crack.
fn speckles(r: &mut Rng, free: &dyn Fn(Vec2) -> f32) -> Vec<(Vec2, Mesh)> {
    let mut o: Vec<(Vec2, Mesh)> = Vec::new();
    let mut taken: Vec<(Vec3, f32)> = Vec::new();
    for k in 0..900 {
        if o.len() >= 46 {
            break;
        }
        // Few big ones first, then many small ones.
        let size = if o.len() < 9 { r.range(0.038, 0.052) } else if o.len() < 24 { r.range(0.022, 0.034) } else { r.range(0.010, 0.017) };
        let q = Vec2::new(r.range(0.0, TAU), (1.0 - 2.0 * r.unit()).acos());
        let (p, _) = spot(q.x, q.y);
        let apart = 0.16 - 0.0001 * k as f32;
        if q.y < 0.35 || free(q) < size + 0.014 || taken.iter().any(|(t, s)| t.distance(p) < s + size + apart) {
            continue;
        }
        taken.push((p, size));
        let tone = hex(SPECK[0]).lerp(hex(SPECK[1]), r.unit());
        let (a, b, c) = (r.range(0.0, TAU), r.range(0.0, TAU), r.range(0.0, TAU));
        let mut m = Mesh::default();
        let mut put = |d: Vec2| {
            let around = d.x / (WIDE * q.y.sin()).max(0.08);
            let up = d.y / if q.y < PI * 0.5 { WAIST } else { 0.78 };
            let (p, n) = spot(q.x + around, q.y + up);
            m.pos.push(p + n * 0.004);
            m.nrm.push(n);
            m.col.push(tone);
        };
        put(Vec2::ZERO);
        const SIDES: u32 = 14;
        for i in 0..SIDES {
            let t = i as f32 / SIDES as f32 * TAU;
            let l = size * (1.0 + 0.16 * (2.0 * t + a).sin() + 0.10 * (3.0 * t + b).sin());
            put(Vec2::from_angle(t + c) * l * Vec2::new(1.0, 1.12));
        }
        m.idx = (0..SIDES).flat_map(|i| [0, 1 + i, 1 + (i + 1) % SIDES]).collect();
        o.push((q, m));
    }
    o
}

/// A thin dark strip along the first `much` (0 to 1) of a line, running out to a point.
fn ribbon(m: &mut Mesh, line: &Line, much: f32, wide: f32) {
    if much <= 0.0 {
        return;
    }
    let mut p: Vec<(Vec3, Vec3)> = Vec::new();
    for w in line.windows(2) {
        p.extend(between(w[0], w[1], 2).map(|q| spot(q.x, q.y)));
    }
    p.push(spot(line[line.len() - 1].x, line[line.len() - 1].y));
    let long: f32 = p.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
    let end = long * much.min(1.0);
    let base = m.pos.len() as u32;
    let (mut s, mut n) = (0.0, 0);
    for i in 0..p.len() {
        let (a, up) = p[i];
        let along = (p[(i + 1).min(p.len() - 1)].0 - p[i.saturating_sub(1)].0).normalize_or_zero();
        let far = if i > 0 { a.distance(p[i - 1].0) } else { 0.0 };
        s += far;
        let over = s > end && i > 0;
        // The last piece ends where the crack does.
        let a = if over { a.lerp(p[i - 1].0, ((s - end) / far.max(1e-4)).min(1.0)) } else { a };
        let half = wide * 0.5 * part(0.0, 0.16, end - s.min(end)).max(0.12);
        let side = up.cross(along) * half;
        m.pos.extend([a - side + up * 0.005, a + side + up * 0.005]);
        m.nrm.extend([up; 2]);
        m.col.extend([hex(CRACK); 2]);
        n += 1;
        if over {
            break;
        }
    }
    for i in 0..n - 1 {
        let a = base + i * 2;
        m.idx.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
}
