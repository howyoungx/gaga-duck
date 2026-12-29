//! Soap foam: balls that have grown into one another, with one brown line around all of them and none between them.
//!
//! A ball looks the same from all sides. So only the half that faces us is made, always with as many corners; and its line runs only
//! where it does not lie before or behind another ball of the same heap. Where they melt into one another is worked out anew when they
//! have moved beside each other, and not for every breath: that is most of what a heap costs.
//!
//! Three heaps make somebody else of the duck: a white beard, a lion's mane, a pointed hat. Their balls sit on its skin and go where that
//! goes (`Rig::near`). In a tub none of them goes down further than its brim: there they lie around the duck like the cream around a cake.
//!
//! (`optimize(size)`: everybody who opens the page fetches all of this, and made small it draws as fast.)
use super::{line, tub};
use crate::light;
use crate::look;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Dot, Hook, Paint, Part, Rig};
use crate::util::{lerp, smooth};
use glam::{vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// A cold white: beside its cream-coloured skin it is still another one.
const COLOUR: u32 = 0xEAF6FB;
/// So far on both sides of the crease between two balls they take after each other (duck units).
const MELT: f32 = 0.05;
/// And there it is darker by so much.
const CREASE: f32 = 0.16;
/// The line lies so far behind the rim of its ball.
const BEHIND: f32 = 0.02;
/// Balls that are so much further away do not belong to this side of the heap.
const APART: f32 = 0.7;

/// A ball of foam on the stage.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub at: Vec3,
    /// How large it gets, and how much of that it is already (0 to 1).
    pub r: f32,
    pub grown: f32,
}

/// Balls that lie together: with one line around them.
#[derive(Default)]
pub struct Heap {
    /// How the balls lay when somebody last looked where they meet, and from where that was.
    was: Vec<Ball>,
    seen: (Vec3, f32),
    /// Which way each corner lies from the middle of its ball.
    ways: Vec<Vec3>,
    /// Between which of its corners a ball has no line; and where those of its line are, counted in corners: where it goes behind another
    /// ball it ends right there.
    gone: Vec<bool>,
    ends: Vec<f32>,
    foam: Mesh,
    rim: Mesh,
}

impl Heap {
    /// Puts it into the picture. Give it the same balls in the same order every time, also those that are not there yet (0 grown).
    pub fn draw(&mut self, rig: &mut Rig, balls: &[Ball], cam: &Cam) {
        self.lay(rig, balls, cam, &|_, _| false);
    }
    /// `under`: whether that place on that ball is under the skin.
    #[optimize(size)]
    fn lay(&mut self, rig: &mut Rig, balls: &[Ball], cam: &Cam, under: &dyn Fn(usize, Vec3) -> bool) {
        // As long as it only breathes with the duck, its creases stay as they are: then most of the last picture still holds.
        if self.seen != (cam.ahead(), cam.unit) || self.was.len() != balls.len() || self.moved(balls) {
            self.knead(balls, cam, under);
        }
        let (mut ways, mut ends) = (self.ways.iter().zip(&mut self.foam.pos), self.ends.iter());
        self.rim.pos.clear();
        for b in balls {
            let (n, r) = (sides(b.r, cam), b.r * b.grown);
            ways.by_ref().take(1 + rings(b.r, cam).len() * n).for_each(|(d, p)| *p = b.at + *d * r);
            let (mid, near, wide) = disc(b, cam);
            let pen = if wide < 0.3 { 0.0 } else { light::pen(cam.unit) };
            for k in ends.by_ref().take(n) {
                let out = around(*k, n);
                for by in [-0.5 * pen.min(1.0), pen * line::ink(out, Vec3::ONE).1] {
                    self.rim.pos.push(cam.place(mid + out * (wide + by), near - BEHIND));
                }
            }
        }
        rig.add(&self.foam, &Affine3A::IDENTITY, Paint { gloss: 1, ..Paint::GENTLE }, cam);
        rig.add(&self.rim, &Affine3A::IDENTITY, Paint::GENTLE, cam);
    }

    /// Balls that touch lie differently to each other than when it was kneaded; or there is another ball instead of one (with other corners).
    fn moved(&self, balls: &[Ball]) -> bool {
        let touch = |a: &Ball, b: &Ball| a.at.distance(b.at) < a.r * a.grown + b.r * b.grown + MELT;
        balls.iter().zip(&self.was).enumerate().any(|(i, (a, a0))| {
            a.r != a0.r || (a.r * a.grown - a0.r * a0.grown).abs() > STILL
                || balls[..i].iter().zip(&self.was).any(|(b, b0)| (touch(a, b) || touch(a0, b0)) && (a.at - b.at).distance(a0.at - b0.at) > STILL)
        })
    }

    /// Finds out where they meet: there they melt into one another, and there is no line.
    #[optimize(size)]
    fn knead(&mut self, balls: &[Ball], cam: &Cam, under: &dyn Fn(usize, Vec3) -> bool) {
        let white = hex(COLOUR);
        let us = -cam.ahead();
        let up = us.cross(Vec3::X);
        (self.was, self.seen) = (balls.to_vec(), (cam.ahead(), cam.unit));
        let (foam, rim) = (&mut self.foam, &mut self.rim);
        (self.ways.clear(), self.gone.clear(), self.ends.clear());
        for m in [&mut *foam, &mut *rim] {
            (m.nrm.clear(), m.col.clear(), m.idx.clear());
        }
        let discs: Vec<_> = balls.iter().map(|b| disc(b, cam)).collect();
        for (i, b) in balls.iter().enumerate() {
            let (r, n, rings) = (b.r * b.grown, sides(b.r, cam), rings(b.r, cam));
            // Those that lie before or behind it, or beside it.
            let others: Vec<(Vec3, f32)> = balls.iter().enumerate().filter(|(j, o)| *j != i && o.grown > 0.0).map(|(_, o)| (o.at, o.r * o.grown)).filter(|o| {
                let by = o.0 - b.at;
                by.reject_from(us).length() < o.1 + r + MELT && by.dot(us).abs() < APART
            }).collect();
            let first = self.ways.len() as u32;
            self.ways.push(us);
            for far in rings {
                let high = (1.0 - far * far).sqrt();
                self.ways.extend((0..n).map(|k| {
                    let a = Vec2::from_angle(k as f32 / n as f32 * TAU) * far;
                    Vec3::X * a.x + up * a.y + us * high
                }));
            }
            for d in &self.ways[first as usize..] {
                let at = b.at + *d * r;
                // How deep it is in the one that it is deepest in: there both go over into one another.
                let next = others.iter().map(|o| (o.0.distance(at) - o.1, o.0)).min_by(|a, b| a.0.total_cmp(&b.0));
                let (k, out) = next.map_or((0.0, *d), |(far, c)| (smooth(MELT, -MELT, far), (at - c).normalize_or(us)));
                let (mut n, mut dark) = (d.lerp(out, k), 4.0 * k * (1.0 - k));
                // And where its rim stands before another one it fades into that: an edge between two whites would be a saw.
                let rim = smooth(0.75, 0.0, d.dot(us));
                let behind = others.iter().filter_map(|(c, r)| {
                    let by = at - *c;
                    let flat = by.reject_from(us);
                    let high = (r * r - flat.length_squared()).max(0.0).sqrt();
                    (high > 0.0 && by.dot(us) > high).then(|| (by.dot(us) - high, (flat + us * high) / *r))
                }).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, there)) = behind {
                    (n, dark) = (n.lerp(there, rim), lerp(dark, 0.5, rim));
                }
                foam.nrm.push(n.normalize_or(us));
                foam.col.push(white * (1.0 - CREASE * dark));
            }
            // Where it lies before or behind another ball it has no line of its own: unless one sees skin there and not that ball.
            let (mid, near, wide) = discs[i];
            let lost = |k: f32| {
                let out = around(k, n);
                let (p, at) = (mid + out * wide, b.at + (Vec3::X * out.x - up * out.y) * r);
                discs.iter().zip(balls).enumerate().any(|(j, (d, o))| {
                    j != i && near - d.1 < APART && p.distance(d.0) < d.2 - 0.4 && {
                        let flat = (at - o.at).reject_from(us);
                        !under(j, o.at + flat + us * ((o.r * o.grown).powi(2) - flat.length_squared()).max(0.0).sqrt())
                    }
                })
            };
            let there: Vec<bool> = (0..n).map(|k| !lost(k as f32)).collect();
            self.ends.extend((0..n).map(|k| {
                let (by, k) = (match (there[(k + n - 1) % n], there[k], there[(k + 1) % n]) { (true, false, false) => -1.0, (false, false, true) => 1.0, _ => 0.0 }, k as f32);
                let (mut out, mut inside) = (k + by, k);
                for _ in 0..if by == 0.0 { 0 } else { 4 } {
                    let mid = (out + inside) * 0.5;
                    *if lost(mid) { &mut inside } else { &mut out } = mid;
                }
                inside
            }));
            let q = rim.col.len() as u32;
            for k in 0..n {
                let (l, long) = ((k + 1) % n, n as u32);
                let (k3, l3) = (first + 1 + k as u32, first + 1 + l as u32);
                foam.idx.extend([first, k3, l3]);
                for ring in 0..rings.len() as u32 - 1 {
                    let (a, c) = (k3 + ring * long, l3 + ring * long);
                    foam.idx.extend([a, a + long, c + long, a, c + long, c]);
                }
                rim.col.extend([line::ink(around(k as f32, n), white).0; 2]);
                let (a, c, seen) = (q + 2 * k as u32, q + 2 * l as u32, there[k] || there[l]);
                if seen {
                    rim.idx.extend([a, a + 1, c + 1, a, c + 1, c]);
                }
                self.gone.push(!seen);
            }
        }
        foam.pos.resize(foam.nrm.len(), Vec3::ZERO);
        rim.nrm.resize(rim.col.len(), line::LIT);
    }
}
/// A ball on the screen: its middle, how near that is, and its radius (pixels).
fn disc(b: &Ball, cam: &Cam) -> (Vec2, f32, f32) {
    let [x, y, near, _] = cam.see(b.at);
    (Vec2::new(x, y), near, cam.at(b.at + Vec3::X * b.r * b.grown).x - x)
}
/// The way from its middle to the `k`th corner of its line.
fn around(k: f32, n: usize) -> Vec2 {
    Vec2::from_angle(-k / n as f32 * TAU)
}
/// So far (duck units) balls may move beside each other before anybody sees that their creases have not.
const STILL: f32 = 0.006;
/// Where the rings of corners of a ball are, from its middle (0) to its rim: a large one has more of them. A picture costs most by its
/// corners, and nobody sees so many on a ball of twenty pixels.
fn rings(r: f32, cam: &Cam) -> &'static [f32] {
    if r * cam.unit > 24.0 { &[0.36, 0.66, 0.88, 1.0] } else { &[0.48, 0.82, 1.0] }
}
/// How many corners each has: so many that its rim is a quarter of a pixel at most beside a true circle.
fn sides(r: f32, cam: &Cam) -> usize {
    (4.5 * (r * cam.unit).sqrt()).round().clamp(10.0, 28.0) as usize
}

// ---- who it is ----

/// How a figure of foam is on it in this moment.
#[derive(Clone, Copy, Debug)]
pub struct How {
    /// How much of it there is: 0 nothing, 1 all. It grows evenly, ball after ball.
    pub grown: f32,
    /// Blown or pushed to the right of the picture (below 0: to the left). 0.3 is a lot.
    pub askew: f32,
    /// It slides off: 0 it is in its place, 1 nothing is left. In a tub (that is where `Rig::above` has cut the duck off) it lands on the
    /// brim, lies there, and melts: people see that if all of it takes a second or a little more.
    pub slid: f32,
    /// So high there is water, and a brim around it (`f32::MIN`: there is none).
    pub low: f32,
}
impl How {
    pub const ALL: How = How { grown: 1.0, askew: 0.0, slid: 0.0, low: f32::MIN };
    /// Foam does not sink. A ball that comes down to the water stays on that and drifts out to the brim, and gets smaller there.
    pub fn floats(&self, b: Ball) -> Ball {
        let deep = (self.low + 0.4 * b.r - b.at.y).max(0.0);
        let far = b.at.x.hypot(b.at.z).max(0.01);
        let out = if deep > 0.0 { (far * (1.0 + 0.8 * deep)).min(DRIFTS.max(far - deep)) / far } else { 1.0 };
        Ball { at: vec3(b.at.x * out, b.at.y + deep, b.at.z * out), grown: b.grown * (1.0 - 0.45 * smooth(0.0, 0.6, deep)), ..b }
    }
}
/// Foam that drifts on the water gets so far out from the middle.
const DRIFTS: f32 = 0.90;

/// Around its chin, and a tip that hangs down to its belly.
pub fn beard(rig: &mut Rig, how: &How, cam: &Cam) {
    figure(0, rig, how, cam);
}
/// Around its head.
pub fn mane(rig: &mut Rig, how: &How, cam: &Cam) {
    figure(1, rig, how, cam);
}
/// On top of its head.
pub fn hat(rig: &mut Rig, how: &How, cam: &Cam) {
    figure(2, rig, how, cam);
}

/// A ball of a figure, on the duck at rest.
struct Seat {
    /// Where it comes from, where it belongs, where it is when half of all has slid off, and where it ends.
    way: [Vec3; 4],
    r: f32,
    /// From when on it grows.
    from: f32,
    /// How far it goes when all is blown askew.
    lever: f32,
    /// 1: it goes with the head as that is; 0: with the skin under it.
    head: f32,
    /// So much of what the lower half of its beak does it does, too: a beard wags when somebody talks.
    jaw: f32,
    /// Where it lies when it has come down in a tub: from the middle of that, and so far above its brim.
    lands: Vec3,
}
/// So far from the middle of a tub such a ball lies, and so high above the water (`Rig::level`) the brim is.
const AROUND: f32 = tub::TUB.mouth - 0.05;
const BRIM: f32 = tub::TUB.high - tub::CUT;

#[optimize(size)]
fn seats(who: usize) -> Vec<Seat> {
    // What is on the left is on the right as well.
    let both = |half: &[(f32, f32, f32, f32)]| half.iter().flat_map(|b| [Some(*b), (b.0 > 0.0).then_some((-b.0, b.1, b.2, b.3))]).flatten().enumerate().collect::<Vec<_>>();
    match who {
        0 => {
            // From the edge of its beak down, and as far to both sides as its cheeks go.
            let all = both(&[
                (0.075, 0.805, 0.645, 0.13), (0.230, 0.820, 0.590, 0.13), (0.375, 0.875, 0.495, 0.11), (0.270, 0.690, 0.635, 0.14), (0.105, 0.650, 0.70, 0.16),
                (0.145, 0.540, 0.76, 0.14), (0.0, 0.505, 0.80, 0.15), (0.0, 0.375, 0.79, 0.10),
            ]);
            all.into_iter().map(|(_, (x, y, z, r))| {
                let (at, core) = (vec3(x, y, z), vec3(0.0, 0.66, 0.72));
                // A little heap on the near brim, highest in its middle.
                let (s, c) = (1.4 * x).sin_cos();
                let lands = vec3(s * AROUND, 0.35 * (y - 0.375) * (1.0 - 2.0 * x.abs()), c * AROUND);
                // It begins under its beak, and goes on from there to its cheeks and down.
                let from = 2.1 * (Vec2::new(x, y - 0.70).length() - 0.116);
                let jaw = 0.8 * smooth(0.60, 0.80, y) * smooth(0.50, 0.15, x.abs());
                Seat { way: [core, at, vec3(x * 0.95, y - 0.30, z), vec3(x * 0.8, y - 0.62, z - 0.05)], r, from, lever: 0.95 - y, head: smooth(0.52, 0.86, y), jaw, lands }
            }).collect()
        }
        // Beside its head and above it behind the face; below its chin on the chest, or nobody would see them.
        1 => {
            let all = both(&[
                (0.0, 1.88, -0.30, 0.20), (0.33, 1.825, -0.30, 0.22), (0.608, 1.669, -0.30, 0.20), (0.795, 1.436, -0.30, 0.22), (0.86, 1.16, -0.30, 0.20),
                (0.81, 0.90, -0.18, 0.22), (0.70, 0.70, 0.08, 0.20), (0.50, 0.57, 0.40, 0.22), (0.255, 0.51, 0.62, 0.20), (0.0, 0.49, 0.70, 0.22),
            ]);
            // It comes from the top down both sides, and closes on its chest. (What is there first is still behind its head.)
            all.into_iter().map(|(i, (x, y, z, r))| {
                let back = |down: f32| vec3(x * 0.9, y - down, z - 0.8 * down);
                // All around the duck, one beside the other. (On both sides so much nearer to us that its wings lie under them: the line
                // around a wing is drawn that far before it.)
                let (s, c) = (((i + 1) / 2) as f32 / 9.0 * PI).sin_cos();
                let lands = vec3(s * AROUND * x.signum(), 0.0, 0.25 * s - c * AROUND);
                Seat { way: [vec3(0.95 * x, 1.16 + 0.95 * (y - 1.16), z), vec3(x, y, z), back(0.45), back(0.95)], r, from: 0.08 * ((i + 1) / 2) as f32 - 0.085, lever: 0.2 + 0.55 * (y - 0.44), head: 0.0, jaw: 0.0, lands }
            }).collect()
        }
        _ => {
            let ring = (0..8).map(|i| {
                let a = Vec2::from_angle(i as f32 / 8.0 * TAU);
                // In front it lies lower: there its head is.
                (vec3(a.x * 0.33, 1.865 - 0.045 * a.y, 0.08 + a.y * 0.33), 0.17, 0.03 * i as f32)
            });
            ring.chain([(vec3(0.0, 2.08, 0.05), 0.22, 0.30), (vec3(0.05, 2.26, 0.05), 0.15, 0.50), (vec3(0.0, 2.40, 0.05), 0.09, 0.64)]).map(|(at, r, from)| {
                let round = |by: f32| {
                    let q = Vec2::from_angle(by).rotate(Vec2::new(at.x, at.y - 1.16));
                    vec3(q.x, q.y + 1.16, at.z)
                };
                Seat { way: [vec3(at.x * 0.6, 1.80, at.z), at, round(-0.9), round(-1.8)], r, from, lever: (at.y - 1.80) * 1.6, head: 1.0, jaw: 0.0, lands: at }
            }).collect()
        }
    }
}

/// In a tub the last ball has come down to the brim when so much of the way is over; the rest of the time all of them melt.
const LANDS: f32 = 0.45;
/// So much nearer to us than it is a ball is drawn when it lies between us and the skin that it sits on, by figure: then all of it is seen.
const NEARER: [f32; 3] = [0.10, 0.35, 0.24];

#[optimize(size)]
fn figure(who: usize, rig: &mut Rig, how: &How, cam: &Cam) {
    /// For every ball which dot of the skin is under it at each stop of its way, how far before that it is there, and which way that is.
    /// And a dot on the lower half of its beak.
    type Seated = (Vec<(Seat, [(Dot, f32, Vec3); 4])>, Dot);
    thread_local!(static SEATED: RefCell<[Option<Rc<Seated>>; 3]> = RefCell::default());
    if how.grown <= 0.0 || how.slid >= 1.0 {
        return;
    }
    let all = SEATED.with_borrow_mut(|s| {
        s[who].get_or_insert_with(|| {
            let on = |p: Vec3| {
                let dot = rig.near(Part::Skin, p);
                let by = (p - rig.lies(&dot)) * look::skin(p).signum();
                (dot, by.length() * look::skin(p).signum(), by.normalize_or(Vec3::Y))
            };
            Rc::new((seats(who).into_iter().map(|s| (s.way.map(on), s)).map(|(d, s)| (s, d)).collect(), rig.near(Part::BeakLow, vec3(0.0, 0.95, 0.80))))
        }).clone()
    });
    let (all, jaw) = &*all;
    let head = rig.snug(Hook::Crown) * Affine3A::from_translation(-rig.rest(Hook::Crown));
    // So far its beak is open.
    let jaw = (rig.stands(jaw, cam).0 - head.transform_point3(rig.lies(jaw))).y.min(0.0);
    let us = -cam.ahead();
    let tub = rig.level().filter(|_| who < 2);
    let mut turned = Vec::with_capacity(all.len());
    let balls: Vec<Ball> = all.iter().map(|(seat, dots)| {
        let [core, a, b, c]: [Vec3; 4] = std::array::from_fn(|i| {
            let (at, out) = rig.stands(&dots[i].0, cam);
            if i == 1 {
                turned.push(Quat::from_rotation_arc(out, dots[i].2));
            }
            let (at, whole) = (at + out * dots[i].1, head.transform_point3(seat.way[i]));
            let out = if who == 2 { head.transform_vector3(Vec3::Z) } else { out };
            at.lerp(whole, seat.head) + us * out.dot(us).max(0.0) * NEARER[who] + Vec3::Y * jaw * seat.jaw
        });
        let grown = smooth(seat.from, seat.from + 0.36, how.grown);
        let t = how.slid;
        let blown = Vec3::X * how.askew * seat.lever;
        if let Some(water) = tub {
            // It falls, and is down the sooner the lower it has been; there it lies, and melts.
            let brim = water + BRIM;
            let down = (t / LANDS / lerp(0.45, 1.0, ((a.y - brim) / 1.3).clamp(0.0, 1.0).sqrt())).min(1.0).powi(2);
            let left = smooth(1.0, 0.70, t);
            let lies = vec3(seat.lands.x, brim + (seat.lands.y + 0.45 * seat.r) * left, seat.lands.z);
            let at = (core.lerp(a, lerp(0.3, 1.0, grown)) + blown).lerp(lies, down);
            // What the duck takes down with it does not go under: it stays on the water around its neck, or on the brim if it hangs over
            // that, and there is soon nothing left of it.
            // (Squashed flat it is lower, too.)
            let sunk = (0.80 * seat.way[1].y).min(brim) - at.y;
            let on = Vec2::new(at.x, at.z).clamp_length_max(AROUND);
            let high = lerp(water, brim, smooth(AROUND - 0.20, AROUND - 0.05, on.length()));
            let at = at.lerp(vec3(on.x, high + 0.15 * seat.r, on.y), smooth(0.0, 0.08, sunk));
            // (The last of it would be a dot of ink.)
            let grown = grown * lerp(1.0, 0.9, down) * left * smooth(0.20, 0.0, sunk);
            return Ball { at, r: seat.r, grown: if grown < 0.12 { 0.0 } else { grown } };
        }
        let on = a * ((1.0 - t) * (1.0 - 2.0 * t)) + b * (4.0 * t * (1.0 - t)) + c * (t * (2.0 * t - 1.0));
        let at = core.lerp(on, lerp(0.3, 1.0, grown)) + blown;
        how.floats(Ball { at, r: seat.r, grown: grown * smooth(1.0, 0.55, t) })
    }).collect();
    // (As if the skin there were at rest, and only turned: that is near enough for a piece of a line.)
    let under = |i: usize, p: Vec3| who == 1 && how.slid == 0.0 && look::skin(all[i].0.way[1] + turned[i] * (p - balls[i].at)) < 0.0;
    HEAPS.with_borrow_mut(|h| h[who].lay(rig, &balls, cam, &under));
}

thread_local! {
    /// One for each figure, and one for the brim of the tub.
    static HEAPS: RefCell<[Heap; 4]> = RefCell::default();
}

/// On the brim of a tub (`place`: as that has it): how much of it there is, 0 to 1.
#[optimize(size)]
pub fn suds(rig: &mut Rig, place: &Affine3A, much: f32, cam: &Cam) {
    // Around the brim to the right of the middle (radians), up, how far out, how large. In the middle there is room for its eyes when it sinks.
    const ALL: [[f32; 4]; 12] = [
        [-1.10, 0.58, 0.90, 0.11], [-0.88, 0.61, 0.93, 0.15], [-0.67, 0.58, 0.95, 0.12], [-0.52, 0.56, 0.93, 0.08], [-0.82, 0.77, 0.90, 0.10], [-0.76, 0.46, 1.00, 0.09],
        [0.54, 0.57, 0.93, 0.08], [0.70, 0.60, 0.95, 0.13], [0.90, 0.58, 0.93, 0.12], [1.08, 0.56, 0.90, 0.09], [0.78, 0.74, 0.90, 0.085], [0.12, 0.56, 0.95, 0.06],
    ];
    let balls = ALL.iter().enumerate().map(|(i, [a, y, out, r])| {
        let from = 0.06 * i as f32;
        Ball { at: place.transform_point3(vec3(a.sin() * out, *y, a.cos() * out)), r: *r, grown: smooth(from, from + 0.34, much) }
    }).filter(|b| b.grown > 0.0);
    HEAPS.with_borrow_mut(|h| h[3].draw(rig, &balls.collect::<Vec<_>>(), cam));
}

/// For the turntable of acts/show.rs: a small heap that swells and shrinks.
pub fn show(_: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let heap = RefCell::new(Heap::default());
    Box::new(move |rig, cam, t| {
        let balls: Vec<Ball> = [(-0.60, 0.14), (-0.36, 0.12), (-0.12, 0.10), (0.14, 0.11), (0.40, 0.13), (0.62, 0.12), (-0.24, 0.22), (0.25, 0.20), (0.0, 0.28)].iter().enumerate().map(|(i, (x, r))| {
            let high = if i > 5 { 0.3 + 0.1 * (i % 2) as f32 } else { 0.1 };
            Ball { at: vec3(*x * 1.2, high, 0.0), r: *r, grown: smooth(0.1 * i as f32, 0.1 * i as f32 + 0.5, t) }
        }).collect();
        heap.borrow_mut().draw(rig, &balls, cam);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::TILT;
    use crate::soft::Soft;
    use tub::{Tub, TUB};

    const FIGURES: [fn(&mut Rig, &How, &Cam); 3] = [beard, mane, hat];
    const SIZE: (usize, usize) = (340, 340);

    /// The duck in this position, 100 pixels a unit, with something on it. (Always the same duck: to make one takes much longer than to
    /// draw it.)
    fn picture(pose: &Pose, draw: &dyn Fn(&mut Rig, &Cam)) -> Vec<[u8; 4]> {
        thread_local!(static DUCK: RefCell<(Rig, Raster)> = RefCell::new((Rig::new(), Raster::new(SIZE.0, SIZE.1))));
        let (mut px, cam) = (vec![[0; 4]; SIZE.0 * SIZE.1], Cam::new(170.0, 300.0, 100.0, TILT));
        DUCK.with_borrow_mut(|(rig, raster)| {
            rig.bend(pose, &Soft::default(), &cam);
            rig.pin(pose, &Soft::default());
            draw(rig, &cam);
            rig.draw(raster, &mut px, pose, true, cam.unit);
        });
        px
    }
    fn differ(a: &[[u8; 4]], b: &[[u8; 4]]) -> usize {
        a.iter().zip(b).filter(|(a, b)| (0..4).any(|c| a[c].abs_diff(b[c]) > 3)).count()
    }
    /// The positions that it gets into with foam on it.
    fn positions() -> Vec<Pose> {
        let mut all = vec![Pose::default(); 9];
        (all[1].yaw, all[1].head.y) = (-0.35, -0.45);
        (all[2].yaw, all[2].head.y) = (0.35, 0.45);
        all[3].head = vec3(0.35, 0.1, 0.0);
        all[4].head = vec3(-0.30, 0.0, 0.05);
        all[5].squash = 0.80;
        all[6].squash = 1.12;
        (all[7].roll, all[7].head.z) = (0.14, 0.18);
        (all[8].beak, all[8].head.x) = (1.0, 0.12);
        all
    }

    /// However it turns, its eyes and its beak look out of the mane as if there were none.
    #[test]
    fn a_lion_sees_where_it_goes() {
        for (i, pose) in positions().iter().enumerate() {
            let bare = picture(pose, &|_, _| {});
            let top = (300.0 - 150.0 * pose.squash) as usize;
            // (When it bows its head its beak goes down into its beard.)
            for (who, figure) in FIGURES.iter().enumerate().skip((i == 4) as usize) {
                let with = picture(pose, &|r, c| figure(r, &How::ALL, c));
                // Dark are its eyes, and orange is its beak (its curl is further up, its feet are further down).
                let covered = |what: &dyn Fn(&[u8; 4]) -> bool| {
                    let all: Vec<_> = bare.iter().zip(&with).take(SIZE.0 * 235).skip(SIZE.0 * top).filter(|(b, _)| b[3] == 255 && what(b)).collect();
                    (all.iter().filter(|(b, w)| (0..3).any(|c| b[c].abs_diff(w[c]) > 12)).count(), all.len())
                };
                let (eyes, beak) = (covered(&|p| p[0] < 110), covered(&|p| p[0] >= 110 && p[0] > p[2].saturating_add(110)));
                assert!(eyes.1 > 150 && beak.1 > 500, "{eyes:?} {beak:?}");
                assert!(eyes.0 < 3 && beak.0 * 20 < beak.1, "position {i}, figure {who}: of its eyes and of its beak are covered {eyes:?}, {beak:?}");
            }
        }
    }

    /// Rubbed a little more it is a little more: it never leaps, and never gets less.
    #[test]
    fn it_grows_evenly() {
        let pose = Pose::default();
        let bare = picture(&pose, &|_, _| {});
        for (who, figure) in FIGURES.iter().enumerate() {
            let much: Vec<usize> = (0..=40).map(|i| differ(&bare, &picture(&pose, &|r, c| figure(r, &How { grown: i as f32 / 40.0, ..How::ALL }, c)))).collect();
            assert!(much[0] == 0 && much[4] > 20, "figure {who}: {much:?}");
            let all = much[40] as f32;
            for (i, w) in much.windows(2).enumerate() {
                let more = (w[1] as f32 - w[0] as f32) / all;
                assert!((-0.004..0.09).contains(&more), "figure {who}, step {i}: {more:.3} of all at once");
            }
            // Each time that people rub it (an eighth of all) one sees that there is more.
            for (i, w) in much.windows(6).enumerate().take(34) {
                assert!(w[5] > w[0] + 20, "figure {who}, from step {i}: nothing comes: {much:?}");
            }
        }
    }

    /// And when it slides off nothing remains.
    #[test]
    fn it_slides_off_to_the_last_ball() {
        let pose = Pose::default();
        let bare = picture(&pose, &|_, _| {});
        for (who, figure) in FIGURES.iter().enumerate() {
            let much: Vec<usize> = (0..=20).map(|i| differ(&bare, &picture(&pose, &|r, c| figure(r, &How { slid: i as f32 / 20.0, ..How::ALL }, c)))).collect();
            let all = much[0];
            assert!(much[20] == 0 && much[19] < all / 12, "figure {who}: {much:?}");
            assert!(much[4] > all / 2, "figure {who} is gone at once: {much:?}");
        }
    }

    /// The same in a tub full of water; with a figure, or without any.
    fn washes(pose: &Pose, figure: &dyn Fn(&mut Rig, &Cam)) -> Vec<[u8; 4]> {
        thread_local!(static VAT: Tub = Tub::new(TUB));
        picture(pose, &|r, c| {
            r.above(tub::CUT, c);
            VAT.with(|t| t.draw(r, &Affine3A::IDENTITY, true, c));
            tub::water(r, &Affine3A::IDENTITY, &TUB, tub::WATER, c);
            figure(r, c);
        })
    }
    /// The row of pixels in which the near brim is.
    fn brim() -> f32 {
        Cam::new(170.0, 300.0, 100.0, TILT).at(vec3(0.0, TUB.high, TUB.mouth - 0.5 * tub::THICK)).y
    }
    /// How far below that (duck units) a figure is seen, and how much there is of it.
    fn hangs(bare: &[[u8; 4]], with: &[[u8; 4]]) -> (f32, usize) {
        let there = |y: usize| (0..SIZE.0).filter(|x| { let i = y * SIZE.0 + x; (0..4).any(|c| bare[i][c].abs_diff(with[i][c]) > 12) }).count();
        let rows: Vec<usize> = (0..SIZE.1).map(there).collect();
        (rows.iter().rposition(|n| *n > 0).map_or(-1.0, |y| (y as f32 - brim()) / 100.0), rows.iter().sum())
    }

    /// In a tub nothing comes out through the wood, neither when it slides off nor when the duck goes under with it: it lies down on the
    /// brim, all around like the cream around a cake, and melts there.
    #[test]
    fn in_a_tub_it_ends_on_the_brim() {
        for (who, figure) in FIGURES.iter().enumerate().take(2) {
            for yaw in [0.0, -0.4, 0.4] {
                let mut pose = Pose { squash: 0.95, yaw, ..Pose::default() };
                let bare = washes(&pose, &|_, _| {});
                let slides = |slid: f32| hangs(&bare, &washes(&pose, &|r, c| figure(r, &How { slid, ..How::ALL }, c)));
                let first = slides(0.0);
                for i in 1..=20 {
                    let (low, much) = slides(i as f32 / 20.0);
                    assert!(low < if i < 9 { first.0 + 0.02 } else { 0.15 }, "figure {who}, turned {yaw}, step {i}: it hangs {low:.2} below the brim (before it slid {:.2})", first.0);
                    // There it lies for a while, and people see it.
                    assert!(i < 9 || i > 14 || much > first.1 / 4, "figure {who}, turned {yaw}, step {i}: {much} pixels of {}", first.1);
                    assert!(i < 20 || much == 0);
                }
                for deep in [0.15, 0.30, 0.45, 0.56, 0.80, 0.98] {
                    // (Far down it holds its beak up and back, or that would stick in the wood.)
                    let low = smooth(0.30, 0.50, deep);
                    (pose.at.y, pose.squash, pose.head.x, pose.crane.z) = (-deep, 0.92, 0.16 * low, -0.10 * low);
                    let bare = washes(&pose, &|_, _| {});
                    let with = washes(&pose, &|r, c| figure(r, &How::ALL, c));
                    let (low, _) = hangs(&bare, &with);
                    assert!(low < if deep < 0.2 { 0.28 } else { 0.20 }, "figure {who}, turned {yaw}, {deep} under water: it hangs {low:.2} below the brim");
                    // And what is left of its face above the water one still sees: dark are its eyes, and orange is its beak (as is its curl:
                    // but that is above its forehead).
                    let forehead = Cam::new(170.0, 300.0, 100.0, TILT).at(vec3(0.0, 1.55 * 0.92 - deep, 0.6)).y;
                    let face = |p: &[u8; 4]| p[3] == 255 && (p[0] < 110 || p[0] > p[2].saturating_add(110));
                    let (all, lost) = bare.iter().zip(&with).take(SIZE.0 * brim() as usize).skip(SIZE.0 * forehead as usize).filter(|(b, _)| face(b)).fold((0, 0), |n, (b, w)| (n.0 + 1, n.1 + (0..3).any(|c| b[c].abs_diff(w[c]) > 12) as usize));
                    assert!(lost * 20 < all.max(300), "figure {who}, turned {yaw}, {deep} under water: {lost} of {all} pixels of its face are covered");
                }
            }
        }
    }

    /// A beard begins at its beak: with skin between them it would be a bib.
    #[test]
    fn a_beard_hangs_from_its_beak() {
        for squash in [0.95, 1.0] {
            let pose = Pose { squash, ..Pose::default() };
            let [bare, with] = [picture(&pose, &|_, _| {}), picture(&pose, &|r, c| beard(r, &How::ALL, c))];
            for x in [160, 165, 170, 175, 180] {
                let column = |y: usize| y * SIZE.0 + x;
                let lips = (100..260).rfind(|y| { let p = bare[column(*y)]; p[0] > p[2].saturating_add(110) }).expect("a beak");
                let foam = (lips..260).find(|y| (0..3).any(|c| bare[column(*y)][c].abs_diff(with[column(*y)][c]) > 6)).expect("a beard");
                assert!(foam - lips < 4, "{} pixels of skin between them at {x}", foam - lips);
            }
        }
    }

    /// As long as it only breathes nobody looks for its creases again: only then does it cost next to nothing.
    #[test]
    fn a_breath_does_not_knead_it() {
        let cam = Cam::new(170.0, 300.0, 100.0, TILT);
        let balls: Vec<Ball> = (0..6).map(|i| Ball { at: vec3(0.16 * i as f32, 0.5, 0.0), r: 0.14, grown: 1.0 }).collect();
        let (mut rig, mut heap) = (Rig::new(), Heap::default());
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        heap.draw(&mut rig, &balls, &cam);
        let first = (heap.foam.col.clone(), heap.gone.clone(), heap.foam.pos.len(), heap.rim.pos.len());
        let moved = |far: f32, by: f32| balls.iter().enumerate().map(|(i, b)| Ball { at: b.at + Vec3::Y * (far + by * (i % 2) as f32), ..*b }).collect::<Vec<_>>();
        let up = moved(0.3, 0.004);
        assert!(!heap.moved(&up));
        heap.draw(&mut rig, &up, &cam);
        assert!(heap.foam.col == first.0 && heap.gone == first.1);
        assert!(heap.moved(&moved(0.0, 0.03)), "they lie differently now");
        // Some are not there yet: then there are as many corners all the same.
        let few: Vec<Ball> = balls.iter().enumerate().map(|(i, b)| Ball { grown: (i % 2) as f32, ..*b }).collect();
        heap.draw(&mut rig, &few, &cam);
        assert_eq!((heap.foam.pos.len(), heap.rim.pos.len()), (first.2, first.3));
        assert!(heap.foam.pos.iter().chain(&heap.rim.pos).chain(&heap.foam.nrm).all(|p| p.is_finite()));
    }

    /// Bubbles come and go in the same places of a heap, small ones and large ones: each has as many corners as it needs, even while it is
    /// not there yet.
    #[test]
    fn another_ball_may_take_its_place() {
        let cam = Cam::new(170.0, 300.0, 100.0, TILT);
        let (mut rig, mut heap) = (Rig::new(), Heap::default());
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        for r in [0.05, 0.30, 0.09, 0.20, 0.06] {
            for grown in [0.0, 0.004, 1.0] {
                let balls = [Ball { at: vec3(0.0, 0.5, 0.0), r: 0.12, grown: 1.0 }, Ball { at: vec3(0.9, 0.5, 0.0), r, grown }];
                heap.draw(&mut rig, &balls, &cam);
                let much: usize = balls.iter().map(|b| 1 + rings(b.r, &cam).len() * sides(b.r, &cam)).sum();
                assert_eq!((heap.foam.pos.len(), heap.ways.len()), (much, much), "{r}, of which {grown} is there");
                assert!(heap.foam.idx.iter().all(|i| (*i as usize) < much));
            }
        }
    }

    /// One line around all of them, and none between them.
    #[test]
    fn there_is_one_line_around_all() {
        let cam = Cam::new(170.0, 300.0, 100.0, TILT);
        let (mut rig, mut heap) = (Rig::new(), Heap::default());
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        let balls: Vec<Ball> = [(0.0, 0.0, 0.2), (0.2, 0.05, 0.16), (-0.18, 0.02, 0.15), (0.05, 0.2, 0.13)].iter().map(|(x, y, r)| Ball { at: vec3(*x, 0.5 + y, *x), r: *r, grown: 1.0 }).collect();
        heap.draw(&mut rig, &balls, &cam);
        let discs: Vec<_> = balls.iter().map(|b| disc(b, &cam)).collect();
        let (mut k, mut long) = (0, 0.0);
        for (i, b) in balls.iter().enumerate() {
            let n = sides(b.r, &cam);
            for c in 0..n {
                let first = k - c;
                let [from, to] = [c, (c + 1) % n].map(|c| discs[i].0 + around(heap.ends[first + c], n) * discs[i].2);
                if !heap.gone[k] {
                    long += from.distance(to);
                    let mid = (from + to) * 0.5;
                    let deep = discs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, d)| d.2 - mid.distance(d.0)).fold(f32::MIN, f32::max);
                    assert!(deep < 2.5, "ball {i}, piece {c}: a line {deep:.1} pixels inside of another ball");
                }
                k += 1;
            }
        }
        // As long as the way around all of them.
        assert!((150.0..230.0).contains(&long), "{long}");
    }
}
