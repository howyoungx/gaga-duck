//! A round of water in the desktop: the duck dives into it.
use super::Ctx;
use crate::canvas::{put, tone, Block, Canvas};
use crate::pose::Pose;
use crate::rig::Cam;
use crate::synth::Sound::{self, *};
use crate::util::{bump, lerp, smooth};
use glam::{vec2, Vec2, Vec3, Vec4};
use std::cell::RefCell;

/// Half as wide as it is, in duck units: there is water to be seen on both sides of a duck. So much flatter it looks; and so
/// much lower than the feet its middle is seen, for most of it lies before the duck.
const WIDE: f32 = 1.26;
const FLAT: f32 = 0.2;
const LOW: f32 = 0.05;
/// So much of the screen it needs on both sides of its middle, and below the feet of a duck in it.
const ACROSS: f32 = WIDE + 0.02;
const BELOW: f32 = LOW + FLAT * WIDE + 0.02;
/// So high the duck leaps out of it when it is cut short.
const LEAP: f32 = 0.45;
/// What goes into it as close together as this makes one ring in it.
const CLOSE: f32 = 0.25;

/// What is heard of a dive (`Ctx::score`): water opens; in it goes; bubbles; it paddles, or it would fall over; it comes out,
/// and lands.
pub const DIVE: &[(f32, Sound, f32, f32)] = &[
    (0.55, Plop, 1.5, 0.35), (0.92, Plop, 0.60, 1.0), (0.94, SquishOut, 0.80, 0.55), (1.65, Plop, 1.8, 0.35), (2.30, Plop, 2.1, 0.30), (3.42, Flap, 1.4, 0.30),
    (3.62, Flap, 1.5, 0.30), (3.82, Flap, 1.4, 0.30), (4.92, Plop, 0.80, 0.90), (5.22, Thud, 1.0, 0.65),
];

#[derive(Default)]
pub struct Pond {
    /// So far open, 0 to 1; and the clock of its waves.
    pub open: f32,
    pub t: f32,
    /// So far beside the spot of the duck it lies, and so far behind it (duck units, up in the picture).
    pub off: Vec2,
    /// The duck is in it with its head down: whatever of it is lower than the water is under it.
    deep: bool,
    /// It was cut short so long ago.
    gone: f32,
    seen: RefCell<Seen>,
}

/// What stands in the water of this picture.
#[derive(Default)]
struct Seen {
    /// The block of the picture that the water is in, and how solid every pixel of it is without the water.
    part: Block,
    dry: Vec<u8>,
    /// From where to where in the picture the duck goes into it. And something else: where, and half as wide as that is.
    dips: Vec<[f32; 2]>,
    /// And how much of that is to be seen on the water, 0 to 1.
    other: Option<(Vec2, f32, f32)>,
    /// For every column of the picture: below this it is under water.
    down: Vec<f32>,
    /// Cut short, the duck has come up again.
    up: bool,
}

impl Pond {
    /// After `gesture::pose`: `t` seconds of the dive have gone by, and the water is so far open. All of it is to be seen, on a
    /// phone, too, and when the duck stands on the taskbar, which would lie over it: if there is no room for that around the
    /// spot, it opens a little beside or behind that. The duck leaps there, and when it leaps out again, back to its spot.
    pub fn dive(&mut self, c: &mut Ctx, t: f32, open: f32) {
        if self.open <= 0.0 {
            // (Once it is there it stays: water does not slide.)
            let (low, high) = (ACROSS - c.free(-1.0), c.free(1.0) - ACROSS);
            let below = (c.area.y + c.area.h - c.spot.y) / c.full();
            self.off = vec2(if low < high { 0.0f32.clamp(low, high) } else { 0.5 * (low + high) }, (BELOW - below).max(0.0));
        }
        (self.open, self.t, self.deep) = (open, t, (0.85..5.05).contains(&t));
        c.pose.at += self.off * smooth(0.70, 0.85, t) * smooth(5.22, 5.05, t);
    }

    /// Cut short, it waits until the duck has come up (see `out`), but not for longer than that takes; then it closes.
    pub fn pack(&mut self, dt: f32) -> bool {
        const WAITS: f32 = 0.32;
        self.gone += dt;
        self.deep &= self.gone < WAITS && !self.seen.get_mut().up;
        self.open -= if self.deep { 0.0 } else { dt / 0.15 };
        self.open > 0.0
    }

    /// Cut short with its head in the water, the duck comes out of that as it does at the end of a dive (see `gesture::pose`): its
    /// middle stays over the spot, and it leaps, so the head is over the water before it swings out beyond the rim. It is on its way
    /// from one pose to another, so far (0 to 1), and `p` is the one between the two.
    pub fn out(from: &Pose, to: &Pose, k: f32, p: &mut Pose) {
        let dives = smooth(-1.3, -2.2, from.pitch);
        if dives > 0.0 {
            let beside = |p: &Pose| 0.7 * p.yaw.sin() * p.pitch.sin();
            p.at += vec2(beside(p) - lerp(beside(from), beside(to), k), LEAP * bump(k)) * dives;
            // (Once it is upright it makes no difference about what it has turned.)
            p.pivot = lerp(p.pivot, from.pivot, dives * smooth(1.0, 0.6, k));
        }
    }

    /// Drops fly up on both sides of a duck that goes in or comes out.
    pub fn splash(&self, c: &mut Ctx) {
        for (far, high) in [(0.92, 0.10), (1.06, 0.26), (0.98, 0.44)] {
            for m in [-1.0, 1.0] {
                let by = vec2(c.rng.range(-0.05, 0.05), c.rng.range(-0.05, 0.05));
                c.fx.drop(self.off + vec2(m * far, high) + by, self.off.y, c.rng);
            }
        }
    }

    /// Takes away what is under water, for `Act::front`: the picture of the duck ends in a curve there, as something round
    /// does. `other`: the spot where something else goes in, half as wide as that is, and how much of a brim it has there (0 to 1).
    pub fn front(&self, c: &mut Canvas, cam: &Cam, other: Option<(Vec3, f32, f32)>) {
        let Seen { part, dry, dips, other: seen, down, up } = &mut *self.seen.borrow_mut();
        dry.clear();
        if self.open <= 0.0 {
            return;
        }
        let (at, u, w, h) = (self.at(cam), cam.unit, c.w, c.h);
        let (mid, r) = self.oval(cam);
        // What it is cut short for may bring things of its own: beyond the rim there is nothing that could hide those.
        let beyond = |x: usize| self.gone > 0.0 && (x as f32 + 0.5 - mid.x).abs() > r.x;
        dips.clear();
        if self.deep && !*up {
            // It goes in where it is as low as the water: in one place, or in several.
            let row = (at.y.max(0.0) as usize).min(h - 1) * w;
            for x in 0..w {
                if beyond(x) {
                    continue;
                }
                let a = c.px[row + x][3] as f32 / 255.0;
                let (from, to) = (x as f32 + 1.0 - a, x as f32 + a);
                match dips.last_mut() {
                    _ if a < 0.1 => {}
                    Some(d) if from - d[1] < CLOSE * u => d[1] = d[1].max(to),
                    _ => dips.push([from, to]),
                }
            }
            dips.retain(|d| d[1] > d[0]);
        }
        *seen = other.map(|(spot, half, brim)| (cam.at(spot), half * u, brim));

        down.clear();
        down.resize(w, if self.deep && !*up { at.y } else { f32::MAX });
        down.iter_mut().enumerate().filter(|(x, _)| beyond(*x)).for_each(|(_, y)| *y = f32::MAX);
        let all = dips.iter().map(|d| (vec2((d[0] + d[1]) * 0.5, at.y), (d[1] - d[0]) * 0.5)).chain(seen.map(|(q, half, _)| (q, half)));
        for (q, half) in all {
            let (from, to) = ((q.x - half).max(0.0) as usize, (q.x + half).ceil().max(0.0) as usize);
            for x in from..to.min(w) {
                let far = (x as f32 + 0.5 - q.x) / half;
                let y = q.y + FLAT * half * (1.0 - far * far).max(0.0).sqrt();
                down[x] = if down[x] == f32::MAX { y } else { down[x].max(y) };
            }
        }
        let top = down.iter().fold(h as f32, |m, y| m.min(*y)).max(0.0) as usize;
        // Cut short, it has come up as soon as next to nothing of it is lower than the water.
        if self.gone > 0.0 && self.deep && !*up {
            let low = |x: usize, y: f32| c.px[..].get((y + 0.05 * u) as usize * w + x).is_some_and(|p| p[3] > 128);
            *up = !down.iter().enumerate().any(|(x, y)| *y < f32::MAX && low(x, *y));
        }
        if top < h {
            let px = c.on([0, top, w, h]);
            for y in top..h {
                for (p, y1) in px[y * w..(y + 1) * w].iter_mut().zip(&*down) {
                    let k = (y1 - y as f32).clamp(0.0, 1.0);
                    if k < 1.0 {
                        *p = p.map(|v| (v as f32 * k) as u8);
                    }
                }
            }
        }

        let (lo, hi) = ((mid - r - 1.0).max(Vec2::ZERO), (mid + r + 2.0).max(Vec2::ZERO));
        *part = [lo.x as usize, lo.y as usize, (hi.x as usize).min(w), (hi.y as usize).min(h)];
        for y in part[1]..part[3] {
            dry.extend(c.px[y * w..].iter().take(part[2]).skip(part[0]).map(|p| p[3]));
        }
    }

    /// Where the duck is in it, in the picture; and its middle and its two half axes.
    fn at(&self, cam: &Cam) -> Vec2 {
        cam.at(self.off.extend(0.0))
    }
    fn oval(&self, cam: &Cam) -> (Vec2, Vec2) {
        let wide = WIDE * cam.unit * self.open;
        (self.at(cam) + Vec2::Y * (LOW * cam.unit), vec2(wide, FLAT * wide))
    }

    /// The water itself, for `Act::air`: one can see through it, so clicks go through it, too.
    pub fn air(&self, c: &mut Canvas, cam: &Cam) {
        let seen = self.seen.borrow();
        if self.open <= 0.0 || seen.dry.is_empty() {
            return;
        }
        let (at, u, w) = (self.at(cam), cam.unit, c.w);
        let (mid, r) = self.oval(cam);
        let (shallow, bottom, line, foam) = (tone(0xA6DAF5), tone(0x5AA9DF), tone(0x5795C6), tone(0xFFFFFF));
        // How far outside of an oval a spot is, in pixels; and the same as a part of its size.
        let out = |p: Vec2, r: Vec2| {
            let n = p / r;
            let l = n.length().max(1e-3);
            ((l - 1.0) * l / (n / r).length().max(1e-6), l)
        };
        let stroke = |d: f32, half: f32| (half + 0.5 - d.abs()).clamp(0.0, 1.0);
        let pen = (0.0085 * u).max(0.6);
        // Waves run to its edge, from what stands in it or from where the feet are.
        let ring = |d: &[f32; 2]| (vec2((d[0] + d[1]) * 0.5, at.y), ((d[1] - d[0]) * 0.5).max(1.0));
        let still = [[at.x - 0.42 * u, at.x + 0.42 * u]];
        let from = if seen.dips.is_empty() { &still[..] } else { &seen.dips[..] };
        let part = seen.part;
        let px = c.on(part);
        let mut dry = seen.dry.iter();
        for y in part[1]..part[3] {
            for x in part[0]..part[2] {
                let wet = 1.0 - *dry.next().unwrap_or(&255) as f32 / 255.0;
                let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let (d, l) = out(q - mid, r);
                let there = wet * (0.5 - d).clamp(0.0, 1.0);
                if there <= 0.0 {
                    continue;
                }
                let deep = smooth(1.0, 0.35, l);
                let mut col = shallow.lerp(bottom, deep) * (0.70 * lerp(0.85, 1.0, deep));
                let mut lay = |c: Vec4, a: f32| col = c * a + col * (1.0 - a);
                for (m, half) in from.iter().map(ring) {
                    for k in [0.0, 0.5] {
                        let f = (self.t * 0.55 + k).fract();
                        let a = half + (0.06 + 0.55 * f) * u;
                        // A crest, and a trough on both sides of it. Seen from the side no wave is thinner than a pixel.
                        let (d, _) = out(q - m, vec2(a, FLAT * a));
                        let thin = lerp(0.030 * u, 0.011 * u, (q.y - m.y).abs() / (FLAT * a)).max(1.0);
                        let s = 0.8 * (1.0 - f) * smooth(0.0, 0.15, f);
                        lay(line, 0.40 * s * smooth(2.2 * thin, 0.6 * thin, (d.abs() - 1.4 * thin).abs()));
                        lay(foam, s * smooth(thin, 0.2 * thin, d.abs()));
                    }
                }
                // Around what goes in there is a shade on the water, and a brim of foam.
                for (m, half, k) in seen.dips.iter().map(ring).map(|(m, half)| (m, half, 1.0)).chain(seen.other) {
                    let (d, _) = out(q - m, vec2(half, FLAT * half));
                    lay(line, 0.40 * k * smooth(0.05 * u, 0.0, d));
                    lay(foam, 0.95 * k * stroke(d - 1.6 * pen, 1.3 * pen));
                }
                // Its edge: a dark line, and light on the water beside it.
                lay(foam, 0.75 * stroke(d + 3.4 * pen, 0.9 * pen));
                lay(line, 0.80 * stroke(d + pen, pen));
                put(&mut px[y * w + x], col * (there * smooth(0.0, 0.2, self.open)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts;
    use crate::pet::{Area, Pet};
    use crate::util::Now;

    /// Whatever it is on, one sees that it is in the water, and that nothing has been cut off: there is water on both sides of
    /// all that stands in it, and below it, column for column; and the duck ends there in a curve, not in a straight line.
    /// Where there is only water, clicks go through it.
    #[test]
    fn it_dives_into_water() {
        let noon = Now { unix: 1.8e9, hour: 12, month: 6, day: 15, weekday: 1, ..Now::default() };
        let mut bad = vec![];
        // (So long the water is open, however fast it plays this.)
        for (kind, name, from, to) in [("gesture", "upend", 0.95, 4.64), ("big", "fish", 0.90, 9.25)] {
            for (size, left) in [(2, true), (0, false)] {
                let mut p = Pet::new(7, noon);
                p.memory.born = noon.unix - 1e6;
                (p.settings.size, p.settings.talk) = (size, false);
                p.begin();
                p.tick(0.1, noon);
                // It tips over to where there is room for that.
                let (a, u) = (p.areas[0], p.unit());
                p.spot.x = if left { a.x + 1.3 * u } else { a.x + a.w - 1.3 * u };
                p.home = p.spot;
                p.play(acts::by_name(kind, name).unwrap(), 0.0);
                let mut deepest = 0.0f32;
                for i in 1..=(30.0 * to) as i32 {
                    let t = i as f32 / 30.0;
                    for k in [0.5, 0.0] {
                        p.tick(1.0 / 60.0, noon.later(0.1 + (t - k / 30.0) as f64));
                    }
                    if t < from {
                        continue;
                    }
                    let spot = p.spot;
                    let f = p.frame();
                    let (at, w) = (spot - vec2(f.x as f32, f.y as f32), f.body.w);
                    let solid = |x: usize, y: usize| f.body.px[y * w + x][3];
                    let seen = |x: usize, y: usize| solid(x, y).max(f.air.px[y * w + x][3]) > 60;
                    let rows = (at.y - 0.02 * u) as usize..=(at.y + 0.30 * u) as usize;
                    // The lowest of it in every column, if that is at the water.
                    let ends: Vec<_> = (0..w).map(|x| rows.clone().rev().find(|&y| solid(x, y) > 128)).collect();
                    let Some(l) = ends.iter().position(|y| y.is_some()) else { continue };
                    let r = ends.iter().rposition(|y| y.is_some()).unwrap();
                    let (row, far) = ((at.y + LOW * u) as usize, (0.1 * u) as usize);
                    for (side, x) in [("left", l - far), ("right", r + far)] {
                        if !seen(x, row) {
                            bad.push((name, size, t, format!("no water on the {side}")));
                        } else if (1.6..4.6).contains(&t) && solid(x, row) > 0 {
                            // (No drops fly then.)
                            bad.push((name, size, t, format!("the water on the {side} catches clicks")));
                        }
                    }
                    let dry = (l..=r).filter(|&x| ends[x].is_some_and(|y| !seen(x, y + (0.07 * u) as usize))).count();
                    if dry > 0 {
                        bad.push((name, size, t, format!("{dry} columns of it end where there is no water")));
                    }
                    // Its widest part.
                    let run = ends.chunk_by(|a, b| a.is_some() == b.is_some()).filter(|c| c[0].is_some()).max_by_key(|c| c.len()).unwrap();
                    let flat = run.chunk_by(|a, b| a == b).map(|c| c.len()).max().unwrap();
                    let wide = run.len() as f32 / u;
                    if wide > 0.6 && t < 4.6 {
                        deepest = deepest.max(wide);
                        if flat as f32 > 0.6 * run.len() as f32 {
                            bad.push((name, size, t, format!("cut off straight for {flat} of {} pixels", run.len())));
                        }
                    }
                }
                assert!(deepest > 1.0, "{name}: only {deepest} of it was in the water");
            }
        }
        assert!(bad.is_empty(), "{} times something is wrong, such as {:#?}", bad.len(), bad.iter().step_by(bad.len() / 24 + 1).collect::<Vec<_>>());
    }

    /// All of it is to be seen, on a phone, at both edges of a screen, and when the duck stands on the taskbar. And as soon as
    /// that is out again it stands where it stood before, and is as whole as where there is room.
    #[test]
    fn all_of_it_is_on_the_screen() {
        let noon = Now { unix: 1.8e9, hour: 12, month: 6, day: 15, weekday: 1, ..Now::default() };
        let desk = Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 };
        let phone = |w: f32, scale: f32| Area { w, scale, ..desk };
        let (mut over, mut torn) = (vec![], vec![]);
        for (kind, name, out) in [("gesture", "upend", 5.8), ("big", "fish", 5.6)] {
            for (area, x, size) in [(desk, 800.0, 0), (desk, 800.0, 2), (desk, 0.0, 1), (desk, 1600.0, 0), (phone(390.0, 1.3), 257.0, 1), (phone(360.0, 1.2), 238.0, 1)] {
                let start = |area: Area, spot: Vec2| {
                    let mut p = Pet::new(7, noon);
                    p.memory.born = noon.unix - 1e6;
                    (p.settings.size, p.settings.talk) = (size, false);
                    (p.areas, p.spot) = (vec![area], spot);
                    p.begin();
                    p.play(acts::by_name(kind, name).unwrap(), 0.0);
                    p
                };
                let mut p = start(area, vec2(x, 2000.0));
                // The other one stands in the same place, but there the screen goes on below that.
                let mut free = start(Area { h: 1200.0, ..area }, p.spot);
                let (spot, u) = (p.spot, p.unit());
                for i in 1.. {
                    for p in [&mut p, &mut free] {
                        p.tick(1.0 / 60.0, noon.later(i as f64 / 60.0));
                    }
                    let t = i as f32 / 60.0;
                    if t <= out {
                        // (It has leapt further: for a while its flesh swings in another way.)
                        free.soft = p.soft.clone();
                    }
                    if p.doing() != "upend" {
                        break;
                    } else if i % 4 > 0 {
                        continue;
                    }
                    let f = p.frame();
                    let far = |c: &Canvas| (0..c.w * c.h).filter(|i| {
                        let (x, y) = (f.x as f32 + (i % c.w) as f32, f.y as f32 + (i / c.w) as f32);
                        c.px[*i][3] > 60 && (x < area.x || x >= area.x + area.w || y >= area.y + area.h)
                    }).count();
                    let n = far(f.body) + far(f.air);
                    // (A drop may fly further, and a toe comes down a little lower.)
                    if n as f32 > 0.008 * u * u {
                        over.push((name, area.w, x, size, t, n));
                    }
                    if t > out && x == 800.0 {
                        let duck = |p: &mut Pet| {
                            let f = p.frame();
                            let (left, top) = ((spot.x - 0.45 * u) as i32 - f.x, (spot.y - 1.9 * u) as i32 - f.y);
                            let row = |y: i32| f.body.px[y as usize * f.body.w + left as usize..][..(0.9 * u) as usize].iter().copied();
                            (top..top + (2.0 * u) as i32).flat_map(row).collect::<Vec<_>>()
                        };
                        // (What moves less than a fifth of a pixel is not drawn again.)
                        let (a, b) = (duck(&mut p), duck(&mut free));
                        if a.iter().zip(&b).filter(|(a, b)| a[3].abs_diff(b[3]) > 128).count() > 3 {
                            torn.push((name, size, t));
                        }
                    }
                }
            }
        }
        assert!(over.is_empty(), "{} pictures with water beyond the screen, such as {:#?}", over.len(), over.iter().step_by(over.len() / 24 + 1).collect::<Vec<_>>());
        assert!(torn.is_empty(), "{} pictures in which something of the duck is missing or has moved, such as {:?}", torn.len(), torn.iter().step_by(torn.len() / 24 + 1).collect::<Vec<_>>());
    }

    /// Cut short with its head in the water it leaps out of that where it has gone in: whatever is hidden of it lies behind the water,
    /// comes to be seen bit by bit, and all of that before the water closes.
    #[test]
    fn cut_short_it_comes_out_of_the_water() {
        let noon = Now { unix: 1.8e9, hour: 12, month: 6, day: 15, weekday: 1, ..Now::default() };
        let mut bad = vec![];
        let mut most = 0.0f32;
        for (kind, name, seed, size, cut, what) in [
            ("gesture", "upend", 1, 1, 2.0, 42), ("gesture", "upend", 2, 0, 1.4, 1), ("gesture", "upend", 3, 2, 3.5, 6), ("gesture", "upend", 4, 1, 4.3, 41),
            ("big", "fish", 5, 1, 2.2, 1), ("big", "fish", 6, 0, 3.6, 43), ("big", "fish", 7, 2, 4.74, 165), ("big", "fish", 7, 1, 1.0, 160),
        ] {
            // Both do the same, but to one of them the pond is taken away.
            let mut two = [(); 2].map(|_| {
                let mut p = Pet::new(seed, noon);
                p.memory.born = noon.unix - 1e6;
                (p.settings.size, p.settings.talk) = (size, false);
                (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 1200.0, scale: 1.0 }], vec2(800.0, 800.0));
                p.begin();
                p.play(acts::by_name(kind, name).unwrap(), 0.0);
                p
            });
            let mut last = None;
            for i in 1..=(60.0 * cut) as i32 + 36 {
                for p in &mut two {
                    p.tick(1.0 / 60.0, noon.later(i as f64 / 60.0));
                    if i == (60.0 * cut) as i32 {
                        p.command(what);
                    }
                }
                two[1].rest = None;
                if two[0].rest.is_none() {
                    // (Gone for good: from now on they look the same.)
                    if last.is_some_and(|n| n > 0.02) {
                        bad.push((name, seed, what, i as f32 / 60.0 - cut, format!("the water is gone, and {last:?} of it was still under that")));
                    }
                    last = None;
                    continue;
                }
                let (spot, u) = (two[0].spot, two[0].unit());
                let [wet, dry] = two.each_mut().map(|p| {
                    let f = p.frame();
                    let far = (1.9 * u) as i32;
                    let row = |y: i32| {
                        let row = &f.body.px[(spot.y as i32 + y - f.y) as usize * f.body.w..][..f.body.w];
                        (-far..far).map(|x| row.get((spot.x as i32 + x - f.x) as usize).map_or(0, |p| p[3])).collect::<Vec<_>>()
                    };
                    let down = (spot.y as i32 - f.y + (1.2 * u) as i32).min(f.body.h as i32) - (spot.y as i32 - f.y);
                    (-(0.1 * u) as i32..down).map(row).collect::<Vec<_>>()
                });
                let hidden: Vec<_> = wet.iter().zip(&dry).flat_map(|(a, b)| a.iter().zip(b).enumerate().filter(|(_, (a, b))| **b > 128 && **a < 60)).map(|(x, _)| x as f32 / u - 1.9).collect();
                let n = hidden.len() as f32 / (u * u);
                let beside = hidden.iter().filter(|x| x.abs() > WIDE + 0.02).count();
                if beside > 0 {
                    bad.push((name, seed, what, i as f32 / 60.0 - cut, format!("{beside} pixels of it are hidden where there is no water")));
                }
                most = most.max(n);
                if let Some(was) = last.filter(|was| was - n > 0.30) {
                    bad.push((name, seed, what, i as f32 / 60.0 - cut, format!("in one picture so much of it is there: {:.2}", was - n)));
                }
                last = Some(n);
            }
        }
        assert!(most > 0.8, "only {most} of it was under the water");
        assert!(bad.is_empty(), "{} times something is wrong, such as {:#?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
    }
}
