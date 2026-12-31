//! One corn, and all who are not hungry: they have it by its ends and pull, it gets longer, and in the end somebody goes over backwards with it.
use super::one::Part;
use super::plays::{Corn, EATS, LATE, RUN};
use super::{one, words, Tang, BOX, SEATS};
use crate::acts::keys::osc;
use crate::canvas::{Canvas, Px};
use crate::mesh::Mesh;
use crate::props::food::Food;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig, TILT};
use crate::shape;
use crate::synth::Sound;
use crate::util::{lerp, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::rc::Rc;

/// When it is decided (plays.rs) they go on pulling for so many seconds: then it slips out of their beaks.
pub const HOLDS: f32 = 0.70;
/// So long it is, in duck units, and so far above its middle it is held.
const LONG: f32 = 0.87;
/// Behind the one that has bitten into it there is room for so many more, each by the tail of the one before.
const QUEUE: usize = 2;
/// It flies to whoever has got it in so many seconds.
const FLIES: f32 = 0.22;

/// As it is held now: its two ends (to the right, and up from the place it lay on), and how far its middle hangs.
#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    pub ends: [Vec2; 2],
    pub sag: f32,
    pub eaten: f32,
}
#[derive(Default)]
pub struct Cob {
    /// As it lies on the table, and for which size and how many bites that was drawn.
    flat: Canvas,
    of: (f32, f32),
    pub shown: Option<Shape>,
    pub since: f32,
}

/// Which side of it that one pulls at (1: the right one, 0: from behind), and how many are before it there. None: there is no room.
fn slot(j: usize) -> Option<(f32, usize)> {
    match j {
        2 => Some((0.0, 0)),
        0 | 1 => Some(([1.0, -1.0][j], 0)),
        _ => Some(([1.0, -1.0][(j - 3) % 2], (j - 3) / 2 + 1)).filter(|s| s.1 <= QUEUE),
    }
}
fn all_of(c: &Corn) -> impl Iterator<Item = usize> + '_ {
    c.who.iter().copied().chain(c.boxed().then_some(BOX))
}
fn wins(c: &Corn) -> usize {
    c.wins().unwrap_or(BOX)
}

impl Tang {
    /// Seconds since it has slipped out of all beaks but one.
    fn popped(&self) -> Option<f32> {
        let c = self.corn.as_ref().filter(|c| !c.who.is_empty())?;
        Some(((self.now - c.first - RUN - LATE) / 1000.0) as f32 - HOLDS).filter(|t| *t >= 0.0)
    }
    /// What the corn has everybody do now.
    pub(super) fn corns(&mut self, all: &mut [Part; SEATS + 1]) {
        let now = self.now;
        let popped = self.popped();
        let Some(c) = self.corn.as_ref().filter(|c| !c.who.is_empty()) else { return };
        if c.stage(now) == 3 {
            self.corn = None;
            return;
        }
        let win = wins(c);
        // Where everybody has to be by the time it slips: known to all alike.
        let end = c.first + RUN + LATE + HOLDS as f64 * 1000.0;
        let there = |k: usize| self.ones[k].as_ref().is_some_and(|o| !o.walk.goes(now) && o.walk.done() <= end);
        let sides = all_of(c).enumerate().filter(|(_, k)| there(*k)).filter_map(|(j, _)| slot(j)).fold([0.0; 2], |mut n, s| {
            n[(s.0 < 0.0) as usize] += s.0.abs();
            n
        });
        let hard = smooth(0.25, 1.0, ((now - c.first) / (end - c.first)) as f32);
        let both = sides[0] > 0.0 && sides[1] > 0.0;
        let long = LONG + if both { 1.45 * hard * hard } else { 0.06 * hard };
        // It goes to where there are more of them, and in the end to whoever gets it.
        let more = (sides[0] - sides[1]) / (sides[0] + sides[1]).max(1.0);
        let mid = c.at[0] + 0.34 * more * hard + 0.07 * hard * osc((now % 60_000.0) as f32 * 0.001, 2.6);
        // (All of them have to have room, wherever it lies: then it is drawn to the middle of the pond.)
        let [r, l] = sides.map(|n| if n > 0.0 { long * 0.5 + 1.18 * (n - 1.0) + 1.3 } else { 0.5 });
        let mid = if l < 10.0 - r { lerp(mid, mid.clamp(l, 10.0 - r), smooth(0.0, 0.5, hard)) } else { mid };
        for (j, k) in all_of(c).enumerate() {
            let odd = if (c.n as usize + j) % 2 == 0 { 1.0 } else { -1.0 };
            let (here, s) = (there(k), slot(j));
            let Some(o) = self.ones[k].as_ref() else { continue };
            all[k] = match (popped, s) {
                // (Whoever was thrown at it from afar has not pulled.)
                (Some(t), _) if k == win => Part::Eats(t, if here && s.is_some() { s.map_or(0.0, |s| if s.0 == 0.0 { odd } else { s.0 }) } else { 0.0 }),
                _ if !here => Part::None,
                (Some(t), Some((side, n))) => Part::Sulks(t, if n > 0 { side * 0.6 } else if side == 0.0 { odd * 0.7 } else { side }),
                (Some(t), None) => Part::Sulks(t, 0.0),
                (None, Some((side, n))) => {
                    let x = mid + side * (long * 0.5 - 0.08 + 1.18 * n as f32);
                    Part::Tugs(vec2(x, c.at[1] + if side == 0.0 { -0.22 } else { 0.03 * n as f32 }), -side, if both || side == 0.0 { 0.2 + 0.8 * hard } else { 0.15 })
                }
                (None, None) => Part::Wants((c.at[0] - o.at.x).signum()),
            };
        }
        let Some(t) = popped else { return };
        let mut lost: Vec<usize> = all_of(c).filter(|k| *k != win && there(*k)).collect();
        lost.sort_by(|a, b| self.close(*b).total_cmp(&self.close(*a)));
        let n = c.n as usize;
        let bites = 1 + (t / 0.36) as u32;
        if bites > self.bites && t < 2.4 {
            if std::mem::replace(&mut self.bites, bites) == 0 {
                self.cue(win, Sound::Pop, 0.8, 1.0, 0.0);
                self.cue_later(win, Sound::Thud, 1.0, 0.6, 0.34);
                // Two of those that have not got it say the same, at the same time.
                lost.iter().take(2).for_each(|k| self.says(*k, words::line("tang.lost", n), true));
                self.later.push((now + 900.0, win, words::line("tang.won", n)));
            } else {
                self.cue(win, if bites % 2 == 0 { Sound::Crunch } else { Sound::Chew }, 0.95 + 0.06 * (bites % 3) as f32, 0.9, 0.0);
            }
        }
    }
    /// How near it is to us.
    pub(super) fn close(&self, k: usize) -> f32 {
        self.ones[k].as_ref().map_or(0.0, |o| o.at.y)
    }

    /// Where it is (to the right, and to us; and how high its middle is), and how it is held. All of it hangs on their beaks.
    pub(super) fn cob(&self) -> Option<(Vec2, f32, Shape)> {
        let c = self.corn.as_ref().filter(|c| c.stage(self.now) < 3)?;
        let at = Vec2::from(c.at);
        let steep = self.view.deep / self.view.unit;
        let beak = |k: usize| self.ones[k].as_ref().map(|o| vec2(o.place().x + o.beak.x, o.beak.y - (o.place().y - at.y) * steep));
        // On the ground, one end a little higher.
        let rest = [vec2(at.x + 0.40, 0.10), vec2(at.x - 0.40, 0.26)];
        let lies = Shape { ends: rest, sag: 0.0, eaten: 0.0 };
        let shape = if let Some(t) = self.popped() {
            let k = (t / FLIES).min(1.0);
            let from = self.held;
            let to = beak(wins(c)).unwrap_or(at + Vec2::Y);
            let mid = from.lerp(to + vec2(0.0, 0.06), k) + vec2(0.0, 0.55 * (k * std::f32::consts::PI).sin());
            let turn = Vec2::from_angle(6.0 * (1.0 - k) + 0.12 * osc(t, 2.9)) * (LONG * 0.5);
            Shape { ends: [mid + turn, mid - turn], sag: 0.0, eaten: ((((t - 0.4) / ((EATS / 1000.0) as f32 - HOLDS - 0.7)).clamp(0.0, 0.99) * 5.0).floor() * 0.2).max(0.0) }
        } else {
            let of = |side: f32| all_of(c).enumerate().find(|(j, _)| slot(*j) == Some((side, 0))).map(|q| q.1).filter(|k| self.ones[*k].as_ref().is_some_and(|o| matches!(o.part, Part::Tugs(..))));
            let [r, l, b] = [1.0, -1.0, 0.0].map(|s| of(s).and_then(beak));
            match (r, l, b) {
                (Some(r), Some(l), b) => Shape { ends: [r - vec2(0.12, 0.0), l + vec2(0.12, 0.0)], sag: b.map_or(0.30, |b| (0.5 * (r.y + l.y) - b.y).clamp(-0.5, 0.2)) + 0.05 * osc((self.now % 60_000.0) as f32 * 0.001, 7.0), eaten: 0.0 },
                (Some(r), None, _) => Shape { ends: [r - vec2(0.05, 0.0), r + vec2(-0.72, -0.50)], ..lies },
                (None, Some(l), _) => Shape { ends: [l + vec2(0.72, -0.50), l + vec2(0.05, 0.0)], ..lies },
                (None, None, Some(b)) => Shape { ends: [b + vec2(0.42, -0.1), b - vec2(0.42, 0.1)], ..lies },
                _ => lies,
            }
        };
        let mid = (shape.ends[0] + shape.ends[1]) * 0.5;
        // (Its picture is made around a spot a little above the ground.)
        Some((vec2(mid.x, at.y), mid.y - HIGH, Shape { ends: shape.ends.map(|e| e - mid), ..shape }))
    }
    /// Where its middle was as they still pulled at it. After every step.
    pub(super) fn holds_cob(&mut self, dt: f32) {
        self.pic.since += dt;
        if self.popped().is_none() {
            if let Some((at, up, _)) = self.cob() {
                self.held = vec2(at.x, up + HIGH);
            }
        }
    }
    /// Its picture, if that is another one by now.
    pub(super) fn draws_cob(&mut self, unit: f32) -> bool {
        let Some((_, _, s)) = self.cob() else { return false };
        let new = match &self.pic.shown {
            None => true,
            Some(w) => w.eaten != s.eaten || self.pic.since > 0.03 && ((w.sag - s.sag).abs() * unit > 0.7 || (0..2).any(|i| w.ends[i].distance(s.ends[i]) * unit > 0.7)),
        };
        if !new {
            return false;
        }
        (self.pic.shown, self.pic.since) = (Some(s), 0.0);
        let (w, h) = one::size(unit);
        if self.pic.of != (unit, s.eaten) {
            self.pic.of = (unit, s.eaten);
            self.raster.resize(w, h);
            self.rig.trim();
            self.pic.flat.clear(w, h);
            let cam = Cam::new(w as f32 * 0.5, h as f32 * 0.5, unit, TILT);
            let pose = Default::default();
            self.rig.bend(&pose, &Default::default(), &cam);
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2) * Quat::from_rotation_y(0.5), Vec3::ZERO);
            Food::new(0).draw(&mut self.rig, &place, s.eaten, &cam);
            self.rig.draw(&mut self.raster, &mut self.pic.flat.px, &pose, false, unit);
        }
        self.sheet.clear(w, h);
        let mid = vec2(w as f32 * 0.5, one::feet(unit) - HIGH * unit);
        let ends = s.ends.map(|e| mid + e * vec2(unit, -unit));
        draws_out(&self.pic.flat, &mut self.sheet, ends, s.sag * unit, unit);
        true
    }
}
/// The middle of its picture is so far above the ground.
const HIGH: f32 = 0.20;

/// Lays a corn that lies straight in the middle of its picture between two places, drawn out like dough and bent (`sag` pixels down in the
/// middle). The longer it gets the thinner.
fn draws_out(from: &Canvas, to: &mut Canvas, [a, b]: [Vec2; 2], sag: f32, unit: f32) {
    let (d, mid) = (a - b, vec2(from.w as f32, from.h as f32) * 0.5);
    let long = d.length().max(1.0);
    let (e, n) = (d / long, vec2(-d.y, d.x) / long);
    // (Down in the picture, wherever its ends are.)
    let sag = sag * if n.y < 0.0 { -1.0 } else { 1.0 };
    let whole = LONG * unit;
    let more = (long / whole).max(1.0);
    let wide = 0.36 * unit;
    let reach = vec2(d.x.abs(), d.y.abs()) * 0.5 + Vec2::splat(wide + sag.abs() + 0.1 * unit);
    let c = (a + b) * 0.5;
    let lo = (c - reach).floor().max(Vec2::ZERO);
    let hi = (c + reach).ceil().min(vec2(to.w as f32, to.h as f32));
    for y in lo.y as usize..hi.y as usize {
        for x in lo.x as usize..hi.x as usize {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5) - b;
            let s = p.dot(e) / long;
            let k = s.clamp(0.0, 1.0);
            let slope = 4.0 * sag * (1.0 - 2.0 * k) / long;
            let v = (p.dot(n) - 4.0 * sag * k * (1.0 - k)) / (1.0 + slope * slope).sqrt();
            // In the middle it gives most.
            let thin = lerp(1.0, 1.0 / more.powf(0.85), smooth(0.0, 0.3, k) * smooth(1.0, 0.7, k));
            let u = if s == k { (s - 0.5) * whole } else { (k - 0.5) * whole + (s - k) * long };
            to.px[y * to.w + x] = sample(from, mid + vec2(u, v / thin));
        }
    }
}
fn sample(c: &Canvas, p: Vec2) -> Px {
    let q = p - Vec2::splat(0.5);
    let (i, f) = (q.floor(), q - q.floor());
    if i.x < 0.0 || i.y < 0.0 || i.x as usize + 1 >= c.w || i.y as usize + 1 >= c.h {
        return [0; 4];
    }
    let at = i.y as usize * c.w + i.x as usize;
    let four = [c.px[at], c.px[at + 1], c.px[at + c.w], c.px[at + c.w + 1]];
    if four.iter().all(|p| p[3] == 0) {
        return [0; 4];
    }
    let by = [(1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y];
    std::array::from_fn(|k| four.iter().zip(by).map(|(p, w)| p[k] as f32 * w).sum::<f32>().round() as u8)
}

/// One kernel, on the tip of a beak.
pub fn kernel(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: OnceCell<Rc<Mesh>> = const { OnceCell::new() });
    let mesh = MADE.with(|m| m.get_or_init(|| Rc::new(Mesh::carve(&|p| shape::ellipsoid(p, Vec3::ZERO, vec3(0.085, 0.075, 0.065)), Vec3::ZERO, Vec3::ONE, 5, 0.2, &|p, _| hex(0xFFC21E).lerp(hex(0xFFE682), smooth(-0.03, 0.07, p.y))))).clone());
    rig.add(&mesh, &(*place * Affine3A::from_translation(vec3(0.05, 0.07, 0.02))), Paint::GLOSSY, cam);
}
