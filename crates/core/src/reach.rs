//! A wing that reaches for something: short and thick as it is, it leans out of its shoulder, bends around what is in its
//! way, and lies down where it wants to be. What is too far away it only points at.
use crate::look;
use crate::shape::gradient;
use crate::util::lerp;
use glam::{Affine3A, Mat3, Quat, Vec3};

/// Where a wing reaches to. All on the stage.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reach {
    /// Where its tip lies, which way its feathers point there, and which way their outer side looks.
    pub to: Vec3,
    pub along: Vec3,
    pub out: Vec3,
    /// It comes from so much further out, because there is an edge to get round.
    pub round: f32,
    /// 0: the wing does what the pose says. 1: it is there.
    pub grip: f32,
}

/// A wing at rest: its shoulder, its tip, and which way its outer side looks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arm {
    pub root: Vec3,
    pub tip: Vec3,
    pub out: Vec3,
}

/// Pieces of the way, as long as each other.
const N: usize = 14;
/// So many times as long as at rest a wing gets at most. Longer ones are noodles.
const MOST: f32 = 1.37;
/// The flesh around its shoulder is soft: that slides over the flank towards what is far away. So far at most (radians
/// around the trunk).
const SLIDES: f32 = 0.60;

/// The way a wing takes from its shoulder. All but what it returns is in the axes of the trunk at rest.
pub struct Hose {
    arm: Arm,
    /// At rest: from the shoulder to the tip, and how long that is.
    way: Vec3,
    long: f32,
    /// Spots along the way, how the wing is turned there, and how long it is.
    at: [Vec3; N + 1],
    turn: [Quat; N + 1],
    whole: f32,
    /// From those axes to the stage.
    own: Affine3A,
}

impl Hose {
    /// `joint`: how the pose turns the wing in its shoulder; `own`: from the trunk at rest to the stage, squashed and drawn
    /// out as it is just now.
    pub fn new(r: &Reach, arm: Arm, joint: Quat, own: Affine3A) -> Hose {
        let long = arm.root.distance(arm.tip);
        let way = (arm.tip - arm.root) / long;
        let back = own.inverse();
        let to = back.transform_point3(r.to);
        let along = back.transform_vector3(r.along).normalize_or(way);
        let out = Vec3::from(own.matrix3.transpose() * glam::Vec3A::from(r.out)).normalize_or(arm.out);
        // How the pose has it, and what it reaches for: in between it swings from there to there like any wing, always as
        // thick, and past the body, not through it.
        let (k, was, was_out) = (r.grip.clamp(0.0, 1.0), joint * way, joint * arm.out);
        // The curve from a shoulder that has slid so far, and how long it is.
        const FINE: usize = N * 4;
        let curve = |slides: f32| {
            let (from, side) = slid(arm.root, to, slides);
            let (far, ahead) = (from.distance(to).min(MOST * long), (to - from).normalize_or(way));
            let off = turned(was, (ahead + side * (0.55 + r.round)).normalize_or(side), way, k);
            let end = turned(was, along, way, k);
            let tip = from + turned(was, ahead, way, k) * lerp(long, far, k);
            // Close to its shoulder it makes a bow: it does not get shorter.
            let far = from.distance(tip);
            let bow = far * 0.36 + (long - far).max(0.0) * 0.5;
            let q = [from, from + off * bow, tip - end * (bow + r.round * k * long), tip];
            let fine: [Vec3; FINE + 1] = std::array::from_fn(|i| {
                let t = i as f32 / FINE as f32;
                let u = 1.0 - t;
                q[0] * (u * u * u) + q[1] * (3.0 * u * u * t) + q[2] * (3.0 * u * t * t) + q[3] * (t * t * t)
            });
            let whole = fine.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>().max(1e-3);
            (fine, whole, end)
        };
        // (A trunk that is squashed draws out whatever lies across.)
        let most = MOST * long / [own.matrix3.x_axis, own.matrix3.y_axis, own.matrix3.z_axis].map(|a| a.length()).into_iter().fold(1.0, f32::max);
        // It slides only as far as it has to: until it is just short enough.
        let (mut low, mut high) = (0.0, k * SLIDES);
        let mut best = curve(low);
        if best.1 > most {
            let over = best.1 - most;
            best = curve(high);
            let (mut over, mut under) = (over, most - best.1);
            for _ in 0..5 {
                if under <= 0.0 {
                    break;
                }
                let mid = lerp(low, high, (over / (over + under)).clamp(0.02, 0.98));
                best = curve(mid);
                if best.1 > most {
                    (low, over) = (mid, best.1 - most);
                } else {
                    (high, under) = (mid, most - best.1);
                }
            }
        }
        let (mut fine, mut whole, end) = best;
        if whole > most {
            // It stops on the way there.
            let (from, short) = (fine[0], most / whole);
            fine.iter_mut().for_each(|p| *p = from.lerp(*p, short));
            whole *= short;
        }
        // Evenly spaced along the curve.
        let mut at = [fine[FINE]; N + 1];
        let (mut i, mut gone) = (0, 0.0);
        for (k, p) in at.iter_mut().enumerate().take(N) {
            let goal = whole * k as f32 / N as f32;
            while i + 1 < FINE && gone + fine[i].distance(fine[i + 1]) < goal {
                gone += fine[i].distance(fine[i + 1]);
                i += 1;
            }
            *p = fine[i].lerp(fine[i + 1], ((goal - gone) / fine[i].distance(fine[i + 1]).max(1e-6)).clamp(0.0, 1.0));
        }
        // Its outer side is turned as asked at the tip; from there back it only follows the bends.
        let rest = axes(way, arm.out).transpose();
        let mut turn = [Quat::IDENTITY; N + 1];
        let mut out = turned(was_out, out, arm.out, k);
        for k in (0..=N).rev() {
            let t = (at[(k + 1).min(N)] - at[k.saturating_sub(1)]).normalize_or(end);
            let m = axes(t, out);
            out = m.y_axis;
            turn[k] = Quat::from_mat3(&(m * rest));
            if k < N && turn[k].dot(turn[k + 1]) < 0.0 {
                turn[k] = -turn[k];
            }
        }
        Hose { arm, way, long, at, turn, whole, own }
    }

    /// From a spot of the wing at rest to the stage.
    pub fn bend(&self, p: Vec3) -> Vec3 {
        let v = p - self.arm.root;
        let s = v.dot(self.way);
        // Its feathers keep their size: it is drawn out between them and the shoulder.
        let (x, more) = (s / self.long, self.whole - self.long);
        let d = if more > 0.0 { s + more * (1.0 - (1.0 - x / 0.9).clamp(0.0, 1.0).powi(2)) } else { s * self.whole / self.long };
        let x = d / self.whole * N as f32;
        let i = (x.max(0.0) as usize).min(N - 1);
        let turn = self.turn[i].lerp(self.turn[i + 1], (x - i as f32).clamp(0.0, 1.0));
        self.own.transform_point3(self.at[i].lerp(self.at[i + 1], x - i as f32) + turn * (v - self.way * s))
    }
    /// What it does with a spot and everything close to it.
    pub fn near(&self, p: Vec3) -> Affine3A {
        const STEP: f32 = 0.01;
        let m = Mat3::from_cols_array_2d(&[Vec3::X, Vec3::Y, Vec3::Z].map(|a| ((self.bend(p + a * STEP) - self.bend(p - a * STEP)) / (2.0 * STEP)).to_array()));
        Affine3A::from_mat3_translation(m, self.bend(p) - m * p)
    }
    /// How the feathers are turned, in the axes of the trunk.
    pub fn hand(&self) -> Mat3 {
        Mat3::from_quat(self.turn[N - 1])
    }
}

/// The shoulder, slid over the flank towards `to`: at most by so much (radians around the trunk). And which way is out there.
fn slid(root: Vec3, to: Vec3, most: f32) -> (Vec3, Vec3) {
    let ([mid, half], out) = (look::TRUNK, |p: Vec3| gradient(&look::skin, p));
    if most < 1e-4 {
        return (root, out(root));
    }
    let [a, b] = [root, to].map(|p| (p - mid) / half);
    let (axis, whole) = Quat::from_rotation_arc(a.normalize(), b.normalize_or(a.normalize())).to_axis_angle();
    let (mut p, deep) = (mid + Quat::from_axis_angle(axis, whole.min(most)) * a * half, look::skin(root));
    // As deep in the flesh as before.
    for _ in 0..3 {
        p -= out(p) * (look::skin(p) - deep);
    }
    (p, out(p))
}

/// Between two ways, `k` of it; `by` that side if they point away from each other.
fn turned(a: Vec3, b: Vec3, by: Vec3, k: f32) -> Vec3 {
    (a * (1.0 - k) + b * k + by * (k * (1.0 - k) * (1.0 - a.dot(b)))).normalize_or(by)
}

/// Along, out, and across.
fn axes(along: Vec3, out: Vec3) -> Mat3 {
    let y = (out - along * out.dot(along)).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
    Mat3::from_cols(along, y, along.cross(y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm() -> Arm {
        Arm { root: look::SHOULDER, tip: Vec3::new(0.83, 0.28, -0.05), out: Vec3::new(0.8, 0.4, 0.4).normalize() }
    }

    /// Whatever is near enough it holds; to the rest it points. And always it grows out of its flank.
    #[test]
    fn it_lies_where_it_reaches_and_grows_from_its_shoulder() {
        let arm = arm();
        let long = arm.root.distance(arm.tip);
        for (to, near) in [(Vec3::new(0.60, 0.45, 0.80), true), (Vec3::new(0.95, 0.70, 0.35), true), (Vec3::new(0.45, 0.95, 0.70), true), (Vec3::new(0.70, 2.0, 0.40), false)] {
            let r = Reach { to, along: -Vec3::X, out: Vec3::Z, round: 0.0, grip: 1.0 };
            let h = Hose::new(&r, arm, Quat::IDENTITY, Affine3A::IDENTITY);
            let (tip, root) = (h.bend(arm.tip), h.bend(arm.root));
            assert_eq!(tip.distance(to) < 1e-3, near, "{to}: {tip}");
            assert!((look::skin(root) - look::skin(arm.root)).abs() < 0.05 && root.distance(arm.root) < 0.40, "{to}: its shoulder is at {root}");
            assert!((0.99 * long..1.45 * long).contains(&h.whole), "{to}: {}", h.whole / long);
            // Its outer side looks at us there.
            assert!(!near || (h.turn[N] * axes(h.way, arm.out).y_axis).z > 0.95);
        }
    }

    /// It takes hold of a thing out of any pose, and lets go of it again, without a jump.
    #[test]
    fn it_goes_over_from_the_pose() {
        let (arm, joint) = (arm(), Quat::from_rotation_z(1.2) * Quat::from_rotation_x(0.6));
        let own = Affine3A::from_scale_rotation_translation(Vec3::new(1.05, 0.90, 1.05), Quat::from_rotation_y(0.4), Vec3::new(0.1, 0.2, 0.0));
        let r = Reach { to: Vec3::new(0.60, 0.45, 0.85), along: -Vec3::X, out: Vec3::Z, round: 0.0, grip: 1e-4 };
        let h = Hose::new(&r, arm, joint, own);
        for p in [arm.root, arm.tip, Vec3::new(0.70, 0.50, 0.15), Vec3::new(0.80, 0.40, -0.12)] {
            let want = own.transform_point3(arm.root + joint * (p - arm.root));
            assert!(h.bend(p).distance(want) < 2e-3, "{p}: {} and not {want}", h.bend(p));
        }
    }
}

/// The wings as they are drawn while they reach for something.
#[cfg(test)]
mod films {
    use crate::acts;
    use crate::look;
    use crate::pet::Pet;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::{Cam, Hook, Part, Rig, TILT};
    use crate::soft::Soft;
    use crate::util::Now;
    use glam::Vec3;

    /// Everything in which a wing reaches for something: which act, how, at what hour, and how long.
    const REACHES: &[(&str, &str, u8, f32)] = &[
        ("do", "gym", 15, 34.0), ("do", "gym/alone", 15, 11.0), ("balk", "gym.ears,gym", 15, 2.4), ("balk", "gym.nap,gym", 15, 2.5),
        ("do", "hide,leak", 15, 20.0), ("do", "hide,yours+box", 15, 17.0), ("balk", "hide.spot,hide", 15, 2.4),
        ("sign", "0", 15, 3.0), ("sign", "0:4", 15, 6.0), ("sign", "0:5", 15, 6.0), ("sign", "0:6", 15, 6.0), ("sign", "0:7", 15, 6.0), ("sign", "turn:1", 15, 4.0),
        ("sign", "stow", 15, 4.2), ("sign", "report", 15, 5.0), ("sign", "score:0", 15, 1.4), ("sign", "score:1", 15, 1.4), ("sign", "score:2", 15, 1.4),
        ("sign", "hold:0:arms", 15, 4.0), ("sign", "hold:0:peep", 15, 4.4), ("sign", "hold:0:slip", 15, 4.2), ("sign", "hold:0:read", 15, 4.4),
        ("sign", "hold:0:wipe", 15, 3.6), ("sign", "hold:0:start", 15, 2.0), ("sign", "hold:0:doze", 15, 5.0),
        ("big", "cocoa", 12, 17.0), ("big", "tophat", 12, 22.0), ("big", "flower", 12, 17.0), ("big", "corn", 12, 22.0), ("big", "window", 12, 16.0),
        ("do", "read,umbrella+hat", 15, 34.0), ("do", "read,umbrella+rise", 15, 34.0), ("do", "read/next", 12, 3.3), ("do", "read/along", 12, 4.0), ("balk", "read.out,read", 12, 2.6),
        ("sleep", "asleep day morning", 8, 7.0), ("sleep", "asleep day groggy", 5, 7.0), ("sleep", "kicks night", 23, 8.0),
        ("do", "belly,portrait", 15, 34.0), ("do", "belly,asleep", 15, 33.0), ("balk", "belly.covers,belly", 15, 2.3), ("balk", "belly.dot,belly", 15, 2.3),
        ("do", "work,snatch+face", 15, 34.0), ("do", "work/next", 15, 3.0), ("do", "work/along", 15, 10.0), ("balk", "work.closed,work", 15, 2.7),
        ("claw", "task_failed", 15, 4.2), ("claw", "need_you", 15, 4.2), ("claw", "hello", 15, 4.2), ("claw", "refused", 15, 4.2), ("claw", "wave", 15, 4.2), ("claw", "on", 15, 4.2),
        ("balk", "work.jam,work", 15, 2.5), ("balk", "work.meets,work", 15, 2.5), ("balk", "paper,bath", 15, 2.5),
        ("habit", "read:3", 12, 6.2), ("habit", "strong:3", 12, 6.2), ("habit", "grand:3", 12, 6.2), ("habit", "eat:3", 12, 6.2), ("habit", "hop:3", 12, 6.2),
        ("habit", "soft:3", 12, 6.2), ("recall", "book", 12, 10.0), ("recall", "photo", 12, 10.4),
        ("keeps", "you", 15, 12.0), ("keeps", "play", 15, 12.0), ("keeps", "fluff", 15, 8.0), ("keeps", "fluff:9", 15, 6.0), ("keeps", "made", 15, 10.0), ("keeps", "egg", 15, 7.0),
        ("daily", "chime,door", 15, 6.0), ("daily", "chime,belly", 15, 6.0), ("daily", "chime,forgets", 15, 6.0), ("daily", "chime,six", 15, 5.0),
        ("descend", "heli,5", 15, 9.0), ("descend", "chute,5", 15, 9.0), ("descend", "ski,5", 15, 9.0), ("descend", "lift,5", 15, 9.0),
        ("aide", "thinking", 15, 9.0), ("aide", "running", 15, 13.5), ("aide", "retry", 15, 5.5), ("aide", "waiting", 15, 7.5),
    ];

    /// Plays one of them; `each` sees every picture: seconds since it began, and the duck.
    fn play((name, with, hour, secs): (&str, &str, u8, f32), seed: u64, mut each: impl FnMut(f32, &Pet)) {
        let now = Now { unix: 1.8e9, hour, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(seed, now);
        p.memory.born = 1.7e9;
        p.begin();
        p.play(acts::by_name(name, with).expect("an act"), 0.0);
        for f in 0..(secs * 60.0) as i32 {
            p.tick(1.0 / 60.0, now.later(f as f64 / 60.0));
            // (A wing that draws on its own belly goes by the last picture of that.)
            if with.contains("belly") {
                p.frame();
            }
            each(f as f32 / 60.0, &p);
        }
    }

    const CUTS: usize = 8;
    /// A wing as it is drawn now, cut into slices from its shoulder to its tip: where the middle of each of them is, and how
    /// far its corners are from there.
    fn slices(rig: &Rig, i: usize, cam: &Cam) -> [(Vec3, f32); CUTS] {
        let (part, tip) = [(Part::WingL, Hook::WingL), (Part::WingR, Hook::WingR)][i];
        let root = look::SHOULDER * Vec3::new([1.0, -1.0][i], 1.0, 1.0);
        let way = rig.hook_rest(tip) - root;
        let cut = |p: &Vec3| ((*p - root).dot(way) / way.length_squared() * CUTS as f32).clamp(0.0, CUTS as f32 - 1.0) as usize;
        let all: Vec<(usize, Vec3)> = rig.flesh(part).pos.iter().map(cut).zip(rig.now(part, cam)).collect();
        std::array::from_fn(|k| {
            let own: Vec<Vec3> = all.iter().filter(|a| a.0 == k).map(|a| a.1).collect();
            let mid = own.iter().sum::<Vec3>() / own.len() as f32;
            (mid, (own.iter().map(|p| p.distance_squared(mid)).sum::<f32>() / own.len() as f32).sqrt())
        })
    }

    /// Its wings are short and thick, whatever it does with them: never drawn out by more than half, never folded up to a
    /// stump, and never wrung thin on their way from one thing to another.
    #[test]
    fn its_wings_stay_short_and_thick() {
        let (cam, mut rig) = (Cam::new(0.0, 0.0, 100.0, TILT), Rig::new());
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        let usual = [0, 1].map(|i| slices(&rig, i, &cam));
        let long = |s: &[(Vec3, f32); CUTS]| s.windows(2).map(|w| w[0].0.distance(w[1].0)).sum::<f32>();
        let mut wrong = Vec::new();
        for act in REACHES {
            // So many times as long as at rest, at most and at least; and as thick, where it is thinnest. And when that was.
            let (mut most, mut least, mut thin) = ((0.0, 0.0), (9.0, 0.0), (9.0, 0.0));
            for seed in 1..3 {
                play(*act, seed, |t, p| {
                    rig.reach = p.rig.reach;
                    rig.bend(p.pose(), &p.soft, &cam);
                    for (i, usual) in usual.iter().enumerate() {
                        let now = slices(&rig, i, &cam);
                        let l = long(&now) / long(usual);
                        let w = now.iter().zip(usual).map(|(a, b)| a.1 / b.1).fold(f32::MAX, f32::min);
                        most = if l > most.0 { (l, t) } else { most };
                        least = if l < least.0 { (l, t) } else { least };
                        thin = if w < thin.0 { (w, t) } else { thin };
                    }
                });
            }
            if most.0 > 1.5 || least.0 < 0.7 || thin.0 < 0.7 {
                wrong.push(format!("{} {}: long {most:.2?}, short {least:.2?}, thin {thin:.2?}", act.0, act.1));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// They are long enough all the same: what it holds before itself, they touch.
    #[test]
    fn its_wings_reach_what_they_hold() {
        let (cam, mut rig) = (Cam::new(0.0, 0.0, 100.0, TILT), Rig::new());
        for act in [("sign", "hold:0:start", 15, 2.0), ("sign", "hold:0:arms", 15, 4.0), ("big", "cocoa", 12, 17.0)] {
            play(act, 1, |t, p| {
                rig.reach = p.rig.reach;
                rig.bend(p.pose(), &p.soft, &cam);
                rig.pin(p.pose(), &p.soft);
                for (r, tip) in rig.reach.iter().zip([Hook::WingL, Hook::WingR]) {
                    let off = Vec3::from(rig.hook(tip).translation).distance(r.to);
                    assert!(r.grip < 1.0 || off < 0.1, "{act:?} at {t:.2} s: {off:.2} away from it");
                }
            });
        }
    }

    /// The edge between each wing and the body, as it is drawn now: how many pixels, and how many of them have a line. Its
    /// root grows out of the flesh, without a line: it counts from so much of its length on.
    fn edges(rig: &mut Rig, p: &Pet, from: f32) -> [(u32, u32); 2] {
        const W: usize = 420;
        let cam = Cam::new(210.0, 380.0, 134.0, TILT);
        rig.reach = p.rig.reach;
        rig.bend(p.pose(), &p.soft, &cam);
        let mut out = vec![[255; 4]; W * W];
        rig.draw(&mut Raster::new(W, W), &mut out, p.pose(), true, cam.unit);
        let (wings, skin) = ([Part::WingL, Part::WingR].map(|w| w as u8), Part::Skin as u8);
        let (root, way) = (look::SHOULDER, rig.hook_rest(Hook::WingL) - look::SHOULDER);
        // Which part is seen where.
        let map = rig.fronts(W, W, |m, at, _| {
            let near = wings.contains(&m) && (Vec3::new(at.x.abs(), at.y, at.z) - root).dot(way) < from * way.length_squared();
            [if near { 1.0 } else { (m as f32 + 1.0) * 10.0 / 255.0 }, 0.0, 0.0]
        });
        let part = |x: usize, y: usize| map[y * W + x][0];
        let dark = |x: usize, y: usize| out[y * W + x][..3].iter().map(|c| *c as u32).sum::<u32>() < 645;
        wings.map(|wing| {
            let (mut all, mut lined) = (0, 0);
            for (x, y) in (4..W - 4).flat_map(|y| (4..W - 4).map(move |x| (x, y))) {
                let near = [part(x - 3, y), part(x + 3, y), part(x, y - 3), part(x, y + 3)];
                if part(x, y) == (wing + 1) * 10 && near.contains(&((skin + 1) * 10)) {
                    all += 1;
                    lined += (y - 2..=y + 2).any(|y| (x - 2..=x + 2).any(|x| dark(x, y))) as u32;
                }
            }
            (all, lined)
        })
    }

    /// The line around a wing that holds something, or that lies on its belly, is one line, not dashes.
    #[test]
    fn its_wings_have_a_line_around_them() {
        let (mut rig, mut torn) = (Rig::new(), Vec::new());
        for act in REACHES.iter().filter(|a| a.0 == "sign" || a.1.contains("belly")) {
            let mut n = 0;
            play(*act, 1, |t, p| {
                n += 1;
                if n % 12 > 0 { return }
                for (r, (all, lined)) in p.rig.reach.iter().zip(edges(&mut rig, p, 0.4)) {
                    if r.grip == 1.0 && all > 20 && lined * 20 < all * 19 { torn.push(format!("{} {} at {t:.2} s: {lined} of {all} pixels", act.0, act.1)) }
                }
            });
        }
        assert!(torn.is_empty(), "{torn:#?}");
    }

    /// Nor is its back torn while it feels about behind it: there the body has its line all along both wings.
    #[test]
    fn its_back_has_a_line_before_the_wings() {
        let mut rig = Rig::new();
        // (Once on this side, and once on that.)
        for seed in [1, 3] {
            let mut n = 0;
            play(("sign", "0", 15, 0.72), seed, |t, p| {
                n += 1;
                if n % 3 > 0 || t < 0.28 { return }
                for (all, lined) in edges(&mut rig, p, 0.05) {
                    assert!(all < 20 || lined * 20 >= all * 19, "seed {seed} at {t:.2} s: {lined} of {all} pixels");
                }
            });
        }
    }
}
