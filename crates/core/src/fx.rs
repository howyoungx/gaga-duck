//! Things in the air around it: hearts, notes, sparks; and the shadow under its feet.
//!
//! All of them are painted by one hand (`Canvas::thing`): a clear colour, light from above, a soft shade, and an edge as
//! thin as a hair in a deeper tone of the same colour. So they belong together, can be seen on white paper, and wear no
//! white fringe in the dark.
//!
//! Hearts give way to what is to be read (see bubble.rs): they rise on both sides of a bubble, and end below a board.
//! One that had to leave its way does not come back, or it would dash to and fro whenever the duck hops with a bubble on
//! its head. Among themselves they are like balloons: where it gets narrow they push each other aside.
//!
//! The rest gives way to the duck: dust comes out from behind it, on both sides (that of other things stays with them);
//! stars fly away from its face, and down sails past its head. Only its own breath is before it, for that comes out of its beak.
use crate::acts::Room;
use crate::bubble::{self, Around, Rect};
use crate::canvas::{self, capsule, circle, drop, ink, melt, Canvas, Coat, APRICOT, MILK, SHADE};
use crate::light;
use crate::look;
use crate::pose::{Foot, Pose};
use crate::rig::{astride, upright, Cam, Part, Rig, STEP, TILT};
use crate::soft::{Node, Soft};
use crate::text::tint;
use crate::util::{back_out, lerp, smooth, Rng};
use glam::{Quat, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bit {
    Heart, Star,
    /// Tears and splashes; sweat flies off to the side.
    Drop, Sweat,
    /// A puff of dust. A breath let out: the same little cloud, but it leaves the beak, and drifts aside before the duck.
    Puff, Breath,
    /// A note of music; a letter of sleep; a bit of down that sails to the ground.
    Note, Zed, Feather,
    /// Crumbs and juice, in any colour.
    Crumb(u32),
    /// A snip of coloured paper: thrown up by the handful, it flutters down.
    Confetti(u32),
}

#[derive(Clone, Debug)]
struct Speck {
    bit: Bit,
    at: Vec2,
    v: Vec2,
    size: f32,
    /// Seconds since it came; below 0: it waits for its turn.
    t: f32,
    len: f32,
    /// Makes every one a little different: 0 to TAU.
    spin: f32,
    /// Where it is going to end, as long as nothing is in its way.
    end: Vec2,
    /// So high lies the ground for it.
    low: f32,
    /// Down and paper: at this second it has come down on that. From then on it lies there.
    down: Option<f32>,
    /// Something was: since then it rises straight up, and is going to end so far from there (in the picture, y down).
    off: Cell<Option<Vec2>>,
    /// When it was drawn last, how far off its first way it was then, with all its swaying (y down, too), and how fast it
    /// went there, duck units a second.
    seen: Cell<Option<(f32, Vec2, f32)>>,
    /// Its way past the duck: found when it is drawn for the first time.
    past: Cell<Option<Past>>,
}

/// From where it was then it goes on like in a mirror (-1), and so far away from that way (duck units, y up).
#[derive(Clone, Copy, Debug)]
struct Past {
    from: Vec2,
    flip: Vec2,
    off: Vec2,
    /// Not out from behind something, but before it: only the duck itself hides it then.
    front: bool,
}

/// What dust, stars and down look out for: the picture of the duck and of all that stands with it, and its face there; and
/// where the middle of its head is when it stands still.
struct Duck<'a> {
    body: &'a Canvas,
    rig: &'a Rig,
    head: Vec2,
    /// An egg around its eyes and its beak: the middle, which way its eyes lie, and half its width and height. None: it
    /// has turned its back, or is not there, or hardly any more.
    face: Option<(Vec2, Vec2, Vec2)>,
}

#[derive(Clone, Debug, Default)]
pub struct Fx {
    specks: Vec<Speck>,
}

/// So many at once are enough.
const MOST: usize = 90;
/// What dust does not lie on.
const ITSELF: [Part; 7] = [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR];
/// So near to us they fly: before the duck.
const NEAR: f32 = 0.6;
/// So many duck units a second a heart hurries when it has to go somewhere else.
const HURRY: f32 = 4.0;
/// Stars fly up a little more than down, and lose speed so fast.
const RISE: Vec2 = Vec2::new(0.0, 0.5);
const STAR: f32 = 3.2;
/// And paper so fast.
const FLUTTER: f32 = 1.7;
/// So far from the middle of its head stars end, and down sails past it (duck units).
const PAST: f32 = 0.96;

impl Fx {
    /// `at`: duck units from the feet, y up. Hearts and notes may be popped one by one at the same place: each of them
    /// takes a way of its own, or they would melt into a blob.
    pub fn pop(&mut self, bit: Bit, at: Vec2, rng: &mut Rng) {
        let mut first = Speck::new(bit, at, rng);
        // Several at once from one place: clouds go to both sides in turn, stars to all.
        if let Some(o) = self.specks.last().filter(|o| o.bit == bit && o.t == 0.0 && o.at.distance(at) < 0.05) {
            match bit {
                Bit::Puff | Bit::Breath => first.v.x = -first.v.x.abs() * o.v.x.signum(),
                Bit::Star => first.v = Vec2::from_angle(2.4).rotate((o.v - RISE).normalize_or(Vec2::Y)) * (first.v - RISE).length() + RISE,
                _ => {}
            }
        }
        // What is whistled to one side comes out of a beak that points there, and does not fly back over the face. As all of them
        // go the same way each is quick, or the next one would run into it.
        let away = bit == Bit::Note && at.x.abs() > 0.5;
        if away {
            first.v = Vec2::new(first.v.x.abs().copysign(at.x), first.v.y) * 2.0;
        }
        let mut best = (self.apart(&first), first.clone());
        for k in [1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0].into_iter().filter(|k| *k > 0.0 || !away) {
            // They do not touch.
            if best.0 >= 0.13 {
                break;
            }
            let aside = Vec2::X * k * 0.11 * first.v.x.signum();
            let s = Speck { at: first.at + aside, v: first.v + aside, ..first.clone() };
            let far = self.apart(&s);
            if far > best.0 {
                best = (far, s);
            }
        }
        self.add(best.1);
    }
    /// A drop, over water that lies so high: there it bursts.
    pub fn drop(&mut self, at: Vec2, low: f32, rng: &mut Rng) {
        self.pop(Bit::Drop, at, rng);
        if let Some(s) = self.specks.last_mut() {
            s.low = low;
        }
    }
    /// A breath that is blown somewhere: it leaves `at` so fast that way (duck units a second, y up; it slows down as every breath), and is
    /// gone after so many seconds.
    pub fn blow(&mut self, at: Vec2, v: Vec2, len: f32, rng: &mut Rng) {
        self.add(Speck { v, len, ..Speck::new(Bit::Breath, at, rng) });
    }
    /// How far from all other hearts and notes it is going to stay, measured by their sizes.
    fn apart(&self, s: &Speck) -> f32 {
        let near = |o: &Speck, dt: f32| Some(s.ahead(dt)?.distance(o.ahead(dt)?) / (s.size + o.size));
        self.specks.iter().flat_map(|o| [0.15, 0.4, 0.8, 1.2].into_iter().filter_map(move |dt| near(o, dt))).fold(f32::MAX, f32::min)
    }
    fn add(&mut self, mut s: Speck) {
        if self.specks.len() >= MOST {
            self.specks.remove(0);
        }
        if let Some(drag) = s.drag() {
            s.end = s.at + s.v * (1.0 - (-drag * s.len).exp()) / drag;
        }
        self.specks.push(s);
    }
    /// So many hearts, one after the other, side by side around `at`: big and small, none in front of another.
    pub fn hearts(&mut self, n: usize, at: Vec2, rng: &mut Rng) {
        let wide = (n as f32 * 0.30).min(1.5);
        for i in 0..n {
            let x = if n > 1 { i as f32 / (n - 1) as f32 - 0.5 } else { 0.0 };
            // Neighbours do not come right after each other, and take turns in being big.
            let turn = (i * 2) % n.max(1) + (i * 2) / n.max(1) * (n % 2 == 0) as usize;
            let mut s = Speck::new(Bit::Heart, at + Vec2::new(x * wide, -0.5 * x * x + rng.range(-0.05, 0.05)), rng);
            s.t = -0.11 * turn as f32;
            s.size = if i % 2 == 0 { rng.range(1.05, 1.25) } else { rng.range(0.70, 0.85) };
            s.v.x += x * 0.45;
            self.add(s);
        }
    }
    /// A handful of paper thrown up from `at`, to that side (-1, 1): a snip of every colour. It gets up to 1.6 higher and
    /// 1.2 to the side, and is gone after 2.6 seconds.
    pub fn paper(&mut self, colours: &[u32], at: Vec2, side: f32, rng: &mut Rng) {
        for &rgb in colours {
            self.pop(Bit::Confetti(rgb), at, rng);
            if let Some(s) = self.specks.last_mut() {
                s.v = Vec2::from_angle(TAU * 0.25 - side * rng.range(-0.08, 0.50)) * rng.range(2.2, 4.1);
                s.len = rng.range(2.0, 2.6);
            }
        }
    }
    /// Of the snips that have just been thrown to one side every second one, `n` in all, does not fade when it is down: they lie there between
    /// `near` and `far` (duck units beside its spot), until `ground` sweeps.
    pub fn litter(&mut self, n: usize, near: f32, far: f32, rng: &mut Rng) {
        for (i, s) in self.specks.iter_mut().rev().step_by(2).take(n).enumerate() {
            let to = lerp(near, far, (i as f32 + rng.range(0.1, 0.9)) / n as f32);
            // (That is how far it gets, see `step`.)
            s.v.x = (to * s.at.x.signum() - s.at.x) * FLUTTER;
            (s.len, s.low) = (f32::INFINITY, rng.range(0.0, 0.05));
        }
    }
    /// The duck has gone so far (duck units, y up): paper that is down stays behind, and flutters after it only a little. `sweeps`: what
    /// lies there fades away.
    pub fn ground(&mut self, went: Vec2, sweeps: bool) {
        for s in self.specks.iter_mut().filter(|s| matches!(s.bit, Bit::Confetti(_))) {
            if s.down.is_some() {
                s.at -= went * 0.6;
            }
            if sweeps && s.len.is_infinite() {
                s.len = s.t + 0.5;
            }
        }
    }
    /// All but the snips that lie where they have come down, and stay there.
    fn moving(&self) -> impl Iterator<Item = &Speck> {
        self.specks.iter().filter(|s| !s.lies())
    }
    pub fn step(&mut self, dt: f32) {
        for s in &mut self.specks {
            s.t += dt;
            if s.t < 0.0 {
                continue;
            }
            s.at += s.v * dt;
            let slow = |v: &mut Vec2, k: f32| *v *= (-k * dt).exp();
            match s.bit {
                Bit::Heart | Bit::Note => slow(&mut s.v, 0.8),
                Bit::Zed => slow(&mut s.v, 0.15),
                Bit::Star => slow(&mut s.v, STAR),
                Bit::Puff | Bit::Breath => slow(&mut s.v, 3.5),
                Bit::Drop | Bit::Sweat => {
                    s.v.y -= 4.2 * dt;
                    // It bursts on the ground. (And there it stays: it does not begin to fall again.)
                    if s.bit == Bit::Drop && s.at.y <= s.low && s.v.y < 0.0 {
                        (s.at.y, s.v) = (s.low, Vec2::ZERO);
                        s.len = s.len.min(s.t + SPLASH);
                    }
                }
                // Down sails: it falls slowly, and stops on the ground. (And there it stays, too.)
                Bit::Feather | Bit::Confetti(_) if s.down.is_none() => {
                    let (fall, drag) = if s.bit == Bit::Feather { (0.34, 3.0) } else { (0.75, FLUTTER) };
                    s.v = Vec2::new(0.0, -fall) + (s.v + Vec2::Y * fall) * (-drag * dt).exp();
                    let low = s.low.max(0.02);
                    if s.at.y < low {
                        (s.at.y, s.v, s.down) = (low, Vec2::ZERO, Some(s.t));
                        s.len = if s.len.is_finite() { s.len.min(s.t + 0.7) } else { s.len };
                    }
                }
                Bit::Feather | Bit::Confetti(_) => {}
                Bit::Crumb(_) => {
                    s.v.y -= 5.0 * dt;
                    if s.at.y < 0.02 && s.v.y < 0.0 {
                        s.at.y = 0.02;
                        s.v = if s.v.y < -0.5 { s.v * Vec2::new(0.5, -0.35) } else { Vec2::ZERO };
                    }
                }
            }
        }
        self.specks.retain(|s| s.t < s.len);
    }
    pub fn lively(&self) -> bool {
        !self.specks.is_empty()
    }
    /// What they need of a picture that `had` so much room, now that another one is enough for everything else: each side of it that one of
    /// them still flies about beyond, and nothing of the others.
    pub fn holds(&self, had: Room, now: Room) -> Room {
        let mut r = Room { left: 0.0, right: 0.0, up: 0.0, down: 0.0 };
        for s in &self.specks {
            // (Close to an edge it fades, see `Speck::draw`.)
            let (at, far) = (s.about(), s.reach() * s.size + 0.25);
            for (side, had, now, out) in [(&mut r.left, had.left, now.left, -at.x), (&mut r.right, had.right, now.right, at.x), (&mut r.up, had.up, now.up, at.y), (&mut r.down, had.down, now.down, -at.y)] {
                if out + far > now {
                    *side = had;
                }
            }
        }
        r
    }
    /// Pictures a second that show them well. `unit`: pixels per duck unit, on a screen of the usual fineness.
    pub fn pace(&self, unit: f32) -> f32 {
        // All pop up quickly; then most of them only float, unless they have to give way.
        let hurry = |s: &Speck| s.seen.get().map_or(0.0, |(_, _, speed)| speed);
        let speed = |s: &Speck| if s.t < 0.25 { f32::MAX } else { (s.v.length() + 0.1).max(hurry(s)) * unit };
        self.moving().map(|s| crate::pace::of(speed(s)).max(20.0)).fold(0.0, f32::max)
    }
    /// Where no duck is.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam) {
        self.paint(c, None, cam, [0.0, 0.0, f32::MAX]);
    }
    /// Around the duck, whose picture `body` is. `edge`: the screen begins and ends there (left, top, right; in pixels of the picture).
    pub fn beside(&self, c: &mut Canvas, body: &Canvas, rig: &Rig, pose: &Pose, soft: &Soft, cam: &Cam, edge: [f32; 3]) {
        if self.moving().next().is_some() {
            self.paint(c, Some(&Duck::of(body, rig, pose, soft, cam)), cam, edge);
        }
    }
    fn paint(&self, c: &mut Canvas, duck: Option<&Duck>, cam: &Cam, edge: [f32; 3]) {
        if self.specks.is_empty() {
            return;
        }
        let [left, top, right] = edge;
        let seen = Rect { lo: Vec2::new(left, top).max(Vec2::ZERO), hi: Vec2::new(right.min(c.w as f32), c.h as f32) };
        for (s, mid) in self.places(cam, &bubble::around(c), duck) {
            s.draw(c, cam, mid, duck, seen);
        }
    }
    /// Where in the picture everything is that has come already.
    fn places(&self, cam: &Cam, o: &Around, duck: Option<&Duck>) -> Vec<(&Speck, Vec2)> {
        let u = cam.unit;
        let mut all: Vec<(&Speck, Vec2)> = self.moving().filter(|s| s.t >= 0.0).map(|s| (s, s.place(cam, o, duck))).collect();
        // Beside a bubble there is not much room: a few rounds of pushing, and hearts and notes have parted.
        let rise: Vec<usize> = (0..all.len()).filter(|&i| all[i].0.rises()).collect();
        for _ in 0..4 {
            for (n, &i) in rise.iter().enumerate() {
                for &k in &rise[..n] {
                    let ((a, p), (b, q)) = (all[i], all[k]);
                    let miss = (0.11 * (a.size + b.size) + 0.05) * u - p.distance(q);
                    if miss > 0.0 {
                        let push = (p - q).normalize_or(Vec2::Y) * (0.5 * miss * a.there() * b.there());
                        all[i].1 = o.slide(p, p + push, a.near(u));
                        all[k].1 = o.slide(q, q - push, b.near(u));
                    }
                }
            }
        }
        for (s, mid) in all.iter_mut().filter(|(s, _)| s.drag().is_some()) {
            *mid = s.hurry(*mid, cam, o);
        }
        all
    }
}

impl<'a> Duck<'a> {
    fn of(body: &'a Canvas, rig: &'a Rig, pose: &Pose, soft: &Soft, cam: &Cam) -> Self {
        let at = |x: f32, y: f32, z: f32| Rig::drawn(pose, soft, Vec3::new(x, y, z));
        let [x, y] = look::EYE;
        let [a, b, beak] = [at(x, y, 0.55), at(-x, y, 0.55), Rig::drawn(pose, soft, look::NODES[Node::Beak as usize].0)];
        let us = beak.z - at(0.0, y, 0.0).z;
        let head = cam.at(Vec3::new(pose.at.x, y * pose.size, 0.0));
        let [a, b, beak] = [a, b, beak].map(|p| cam.at(p));
        let (eyes, more) = ((a + b) * 0.5, 0.27 * cam.unit * pose.size);
        let half = Vec2::new(a.distance(b), eyes.distance(beak)) * 0.5 + more;
        let mut duck = Duck { body, rig, head, face: None };
        let mid = (eyes + beak) * 0.5;
        if us > -0.2 && pose.size > 0.6 && duck.over(mid.x as i32, mid.y as i32) > 0 {
            duck.face = Some((mid, (a - b).normalize_or(Vec2::X), half));
        }
        duck
    }
    /// How opaque it is at a pixel, 0 to 255.
    fn over(&self, x: i32, y: i32) -> u32 {
        let (w, h) = (self.body.w as i32, self.body.h as i32);
        if (0..w).contains(&x) && (0..h).contains(&y) { self.body.px[(y * w + x) as usize][3] as u32 } else { 0 }
    }
    /// From where to where it reaches itself, without all that stands with it, so close to a line of the picture.
    fn reach(&self, cam: &Cam, y: f32, near: f32) -> [f32; 2] {
        let on = ITSELF.into_iter().flat_map(|p| self.rig.now(p, cam)).map(|p| cam.at(p)).filter(|p| (p.y - y).abs() < near);
        on.fold([f32::MAX, f32::MIN], |[a, b], p| [a.min(p.x), b.max(p.x)])
    }
    /// What it covers itself, up to its outline, without all that stands with it: in a square of `n` by `n` pixels at `lo`, for
    /// each of them one bit for every one of four by four points.
    fn itself(&self, cam: &Cam, lo: Vec2, n: usize) -> Vec<u16> {
        let (mut on, line) = (vec![0; n * n], light::pen(cam.unit));
        for part in ITSELF {
            let at: Vec<Vec2> = self.rig.now(part, cam).map(|p| cam.at(p) - lo).collect();
            for t in self.rig.flesh(part).idx.chunks_exact(3) {
                let t = [t[0], t[1], t[2]].map(|i| at[i as usize]);
                let (a, b) = (t[0].min(t[1]).min(t[2]) - line, t[0].max(t[1]).max(t[2]) + line);
                if a.max_element() > n as f32 || b.min_element() < 0.0 {
                    continue;
                }
                let points = |a: f32, b: f32| (4.0 * a - 0.5).ceil().max(0.0) as usize..((4.0 * b - 0.5).ceil().max(0.0) as usize).min(4 * n);
                for y in points(a.y, b.y) {
                    // From where to where it reaches so close to this row.
                    let mid = (y as f32 + 0.5) / 4.0;
                    let mut row = [f32::MAX, f32::MIN];
                    for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        let (p, q) = if p.y < q.y { (p, q) } else { (q, p) };
                        if p.y < mid + line && q.y > mid - line {
                            for y in [mid - line, mid + line] {
                                let x = p.lerp(q, ((y - p.y) / (q.y - p.y)).clamp(0.0, 1.0)).x;
                                row = [row[0].min(x), row[1].max(x)];
                            }
                        }
                    }
                    for x in points(row[0] - line, row[1] + line) {
                        on[y / 4 * n + x / 4] |= 1 << (y % 4 * 4 + x % 4);
                    }
                }
            }
        }
        on
    }
    /// How far a pixel is outside of its face (1: on its edge), for something that reaches so far around it.
    fn off(&self, p: Vec2, near: f32) -> f32 {
        self.face.map_or(f32::MAX, |(mid, along, half)| {
            let q = p - mid;
            (Vec2::new(q.dot(along), q.dot(along.perp())) / (half + near)).length()
        })
    }
    /// The nearest place, seen from the middle of its face, where that does not lie over its eyes or its beak.
    fn clear(&self, p: Vec2, near: f32) -> Vec2 {
        let (off, mid) = (self.off(p, near), self.face.map_or(p, |f| f.0));
        if off < 1.0 { mid + (p - mid) / off.max(0.02) } else { p }
    }
    /// Paints something behind it, that reaches so far around `mid`; `front`: before all that stands with it.
    fn behind(&self, c: &mut Canvas, cam: &Cam, mid: Vec2, reach: f32, front: bool, paint: impl Fn(&mut Canvas, Vec2)) {
        let (lo, n) = ((mid - reach).floor(), (2.0 * reach) as usize + 2);
        let mut own = Canvas::new(n, n);
        paint(&mut own, mid - lo);
        let (x, y) = (lo.x as i32, lo.y as i32);
        let itself = if front { self.itself(cam, lo, n) } else { vec![] };
        for (i, p) in own.px.iter_mut().enumerate().filter(|(_, p)| p[3] > 0) {
            let over = itself.get(i).map_or_else(|| self.over(x + (i % n) as i32, y + (i / n) as i32), |b| b.count_ones() * 255 / 16);
            *p = p.map(|v| (v as u32 * (255 - over) / 255) as u8);
        }
        c.lay(&own, x, y, 1.0);
    }
}

/// How long the ring lasts that a drop makes on the ground.
const SPLASH: f32 = 0.24;
/// Notes come in these. (No blue: many a desktop is blue.)
const TUNES: [u32; 4] = [0xFF7F9E, 0xA88BF2, 0xFF9F38, 0x5FC487];

impl Speck {
    fn new(bit: Bit, at: Vec2, rng: &mut Rng) -> Self {
        let (v, len) = match bit {
            Bit::Heart => (Vec2::new(rng.range(-0.14, 0.14), rng.range(0.42, 0.56)), rng.range(1.4, 1.8)),
            Bit::Star => (Vec2::from_angle(rng.range(0.0, TAU)) * rng.range(1.0, 1.9) + RISE, rng.range(0.7, 1.0)),
            Bit::Drop => (Vec2::new(rng.range(-0.35, 0.35), rng.range(0.5, 0.9)), 1.6),
            Bit::Sweat => (Vec2::new(rng.sign() * rng.range(0.7, 1.0), rng.range(0.8, 1.2)), rng.range(0.55, 0.7)),
            Bit::Puff => (Vec2::new(rng.range(-0.8, 0.8), rng.range(0.08, 0.28)), rng.range(0.6, 0.85)),
            Bit::Breath => {
                // It does not stay before the beak, where it would look like foam; what comes out beside that goes on away from it.
                let side = if at.x.abs() > 0.4 { at.x.signum() } else { rng.sign() };
                (Vec2::new(side * rng.range(0.8, 1.2), rng.range(0.08, 0.28)), rng.range(0.6, 0.85))
            }
            Bit::Note => (Vec2::new(rng.sign() * rng.range(0.12, 0.30), rng.range(0.42, 0.55)), rng.range(1.5, 1.9)),
            Bit::Zed => (Vec2::new(rng.range(0.16, 0.24), rng.range(0.26, 0.32)), rng.range(2.1, 2.5)),
            Bit::Feather => (Vec2::new(rng.range(-0.25, 0.25), rng.range(0.2, 0.5)), rng.range(3.4, 4.2)),
            Bit::Crumb(_) => (Vec2::new(rng.range(-0.8, 0.8), rng.range(0.5, 1.2)), rng.range(0.9, 1.3)),
            Bit::Confetti(_) => (Vec2::from_angle(rng.range(0.7, 2.44)) * rng.range(1.4, 3.6), rng.range(2.0, 2.8)),
        };
        let (size, spin) = (rng.range(0.85, 1.15), rng.range(0.0, TAU));
        Speck { bit, at, v, size, t: 0.0, len, spin, end: at, low: 0.0, down: None, off: Cell::default(), seen: Cell::default(), past: Cell::default() }
    }
    /// Half as big as it can get, in duck units, without rim and shade.
    fn reach(&self) -> f32 {
        match self.bit {
            Bit::Heart | Bit::Note => 0.13,
            Bit::Zed => 0.21,
            Bit::Star | Bit::Drop | Bit::Sweat => 0.12,
            Bit::Puff | Bit::Breath => 0.18,
            Bit::Feather => 0.17,
            Bit::Crumb(_) | Bit::Confetti(_) => 0.07,
        }
    }
    /// So much room it needs on every side, in pixels, to be seen.
    fn near(&self, u: f32) -> f32 {
        (self.reach() * self.size + 0.03) * u
    }
    /// A snip that is down, and stays (see `Fx::litter`).
    fn lies(&self) -> bool {
        self.down.is_some() && self.len.is_infinite()
    }
    /// Hearts and notes: none hides another.
    fn rises(&self) -> bool {
        matches!(self.bit, Bit::Heart | Bit::Note)
    }
    /// How much of it is there: it comes, and it fades.
    fn there(&self) -> f32 {
        smooth(0.0, 0.10, self.t) * smooth(0.0, 0.45_f32.min(self.len * 0.4), self.len - self.t)
    }
    /// Where it is, about, after how it was drawn last: duck units from the feet, y up.
    fn about(&self) -> Vec2 {
        match (self.past.get(), self.seen.get()) {
            (Some(p), _) => p.from + (self.at - p.from) * p.flip + p.off,
            (_, Some((_, off, _))) => self.at + off * Vec2::new(1.0, -1.0),
            _ => self.at,
        }
    }
    /// How fast it loses speed, if it is something that only floats about: that can give way.
    fn drag(&self) -> Option<f32> {
        match self.bit {
            Bit::Heart | Bit::Note => Some(0.8),
            Bit::Zed => Some(0.15),
            _ => None,
        }
    }
    /// Where it is going to be in `dt` seconds, if it is a heart or a note, and there then.
    fn ahead(&self, dt: f32) -> Option<Vec2> {
        let (t, drag) = (self.t + dt, self.drag()?);
        (self.rises() && (0.0..self.len).contains(&t)).then(|| self.at + self.v * (1.0 - (-drag * dt.min(t)).exp()) / drag)
    }
    /// Where it is, in pixels: on its way, or beside it since something was there that is to be read; and it sways.
    fn place(&self, cam: &Cam, o: &Around, duck: Option<&Duck>) -> Vec2 {
        let u = cam.unit;
        if let (Some(d), Bit::Puff | Bit::Star | Bit::Feather) = (duck, self.bit) {
            return self.passes(cam, d);
        }
        let (mid, end) = (cam.at(self.at.extend(NEAR)), cam.at(self.end.extend(NEAR)));
        let sway = self.sway().0 * Vec2::new(u, -u);
        if self.drag().is_none() {
            return mid + sway;
        }
        // The letters of sleep go on drifting aside; the others have to rise straight up where it is narrow.
        let (near, below) = (self.near(u), Vec2::new(if self.rises() { end.x } else { mid.x }, mid.y));
        let [mut now, then] = self.off.get().map_or([mid, end], |off| [below, end].map(|p| p + off * u));
        if !o.free(now, then, near) {
            let off = self.aside(mid.y, end, near + 0.04 * u, u, o);
            self.off.set(Some(off / u));
            now = below + off;
        }
        o.slide(now, now + sway, near)
    }
    /// Where it is, on its way past the duck.
    fn passes(&self, cam: &Cam, d: &Duck) -> Vec2 {
        let past = self.past.get().unwrap_or_else(|| self.finds(cam, d));
        self.past.set(Some(past));
        // Dust comes out at once; down is carried aside by the air.
        let gone = match self.bit {
            Bit::Puff => 1.0,
            Bit::Star => 1.0 - (-STAR * self.t).exp(),
            _ => smooth(0.0, 0.9, self.t),
        };
        let at = past.from + (self.at - past.from) * past.flip + past.off * gone + self.sway().0;
        let p = cam.at(at.extend(NEAR));
        if self.bit == Bit::Puff { p } else { d.clear(p, self.reach() * self.size * cam.unit) }
    }
    fn finds(&self, cam: &Cam, d: &Duck) -> Past {
        let (u, mid) = (cam.unit, cam.at(self.at.extend(NEAR)));
        let (way, from) = (self.v.x.signum(), Vec2::new(mid.x - d.head.x, d.head.y - mid.y) / u);
        let own = Past { from: self.at, flip: Vec2::ONE, off: Vec2::ZERO, front: false };
        match self.bit {
            // Out from behind whatever hides it, on its own side unless that is much farther. But what bursts or vanishes
            // beside the duck leaves its cloud right there.
            Bit::Puff => {
                let r = 0.10 * self.size * u;
                let [left, right] = d.reach(cam, mid.y, r);
                // (Between its feet there is not enough room.)
                let open = |x: f32, side: f32| [0.0, 1.2, 2.4].iter().all(|i| [-0.6, 0.0, 0.4].iter().all(|k| d.over((x + side * i * r) as i32, (mid.y + k * r) as i32) < 64));
                let far = |side: f32| {
                    let mut out = (0..).map(|i| i as f32 * 2.0).take_while(|k| (0.0..d.body.w as f32).contains(&(mid.x + side * k)));
                    out.find(|k| open(mid.x + side * k, side)).unwrap_or(f32::MAX)
                };
                // How far that is; before something else that reaches far beyond the duck; and how far the duck reaches.
                let out = |side: f32| {
                    let edge = if side > 0.0 { right - mid.x } else { mid.x - left } + 1.2 * r;
                    let x = far(side);
                    if x > edge + 0.2 * u { (edge.max(0.0), true, edge) } else { (x, false, edge) }
                };
                let (a, b) = (out(way), out(-way));
                let (side, (x, front, edge)) = if a.0 <= b.0 + 0.35 * u { (way, a) } else { (-way, b) };
                let off = if x > 0.0 { (x + 0.5 * r) / u } else { 0.0 };
                // (Close to the duck it goes away from it.)
                let flip = if edge < -0.25 * u { 1.0 } else { side * way };
                Past { flip: Vec2::new(flip, 1.0), off: Vec2::X * side * off, front, ..own }
            }
            // From its head to a place beside or above it, each star to another one.
            Bit::Star if d.face.is_some() && from.y > -0.5 && from.length() < 0.8 => {
                let (out, up) = (from.y.atan2(from.x), TAU * 0.25);
                // (From below the left cheek to the right one it goes over the top.)
                let out = if out < -up { out + TAU } else { out };
                let turn = (self.v - RISE).to_angle().rem_euclid(TAU) / TAU;
                let to = Vec2::from_angle(lerp(out, up, 0.35) + lerp(-0.95, 0.95, turn)) * PAST * lerp(0.75, 1.15, self.size);
                Past { off: to - from - self.v / STAR, ..own }
            }
            Bit::Star => own,
            // Down past its head.
            _ => {
                let side = if from.x.abs() > 0.1 { from.x.signum() } else { way };
                Past { flip: Vec2::new(side * way, 1.0), off: Vec2::X * side * (PAST - from.x * side).max(0.0), ..own }
            }
        }
    }
    /// It rises from this height to `end`, and needs so much room `near` it. How far this way has to be moved to come past
    /// everything that is to be read, in pixels: there are a few places where it could go, and the nearest is the best.
    fn aside(&self, from: f32, end: Vec2, near: f32, u: f32, o: &Around) -> Vec2 {
        let (own, out) = (if end.x < o.head { -1.0 } else { 1.0 }, (end.x - o.head).abs());
        let mut best = (f32::MAX, Vec2::ZERO);
        let mut look = |x: f32, mut down: f32| {
            let x = x.clamp(o.seen.lo.x + near, (o.seen.hi.x - near).max(o.seen.lo.x + near));
            // It ends below all that hangs over this place, but not all of them do so in a row. The lower it begins, the
            // more there is.
            for _ in 0..2 {
                let over = o.solid().filter(|b| x > b.lo.x - near && x < b.hi.x + near && from + down > b.lo.y - near);
                down = down.max(over.fold(o.seen.lo.y, |y, b| y.max(b.hi.y)) + near + 0.02 * self.spin * u - end.y);
            }
            let off = Vec2::new(x - end.x, down);
            // It should not come down before the face.
            let cost = down * if (x - o.head).abs() < 0.8 * u { 3.0 } else { 1.0 } + 0.3 * off.x.abs();
            if cost < best.0 {
                best = (cost, off);
            }
        };
        look(end.x, 0.0);
        // Those that go to the other side make a second row there.
        for (side, row) in [(own, 0.0), (-own, 0.26 * u)] {
            // Beside a cheek.
            look(o.head + side * (0.90 * u + 0.75 * out), row);
            // Right beside the bubble: the farther out, the lower.
            if let Some(b) = o.bubble {
                let edge = if side > 0.0 { b.hi.x + near } else { b.lo.x - near };
                look(edge + side * 0.3 * out, row + 0.5 * out);
            }
        }
        best.1
    }
    /// It is on its way to `to`. When a bubble pops up, or another heart, that may be somewhere else all of a sudden: it
    /// takes a moment to get there, and does not cut corners.
    fn hurry(&self, mut to: Vec2, cam: &Cam, o: &Around) -> Vec2 {
        let (mid, u) = (cam.at(self.at.extend(NEAR)), cam.unit);
        let mut speed = 0.0;
        if let Some((t, last, _)) = self.seen.get() {
            let (from, dt) = (mid + last * u, self.t - t);
            to = o.slide(from, from + (to - from).clamp_length_max(HURRY * dt * u), self.near(u));
            speed = to.distance(from) / u / dt.max(1e-3);
        }
        self.seen.set(Some((self.t, (to - mid) / u, speed)));
        to
    }
    /// It swings; on the ground no more.
    fn wave(&self, speed: f32) -> (f32, f32) {
        (self.down.unwrap_or(self.t) * speed + self.spin).sin_cos()
    }
    /// How far it sways off its way, y up, and how it leans meanwhile.
    fn sway(&self) -> (Vec2, f32) {
        match self.bit {
            Bit::Heart | Bit::Note => {
                let (s, k) = self.wave(3.4);
                (Vec2::X * s * 0.055 * (self.t * 2.0).min(1.0), k * 0.24)
            }
            Bit::Zed => {
                let (s, k) = self.wave(2.2);
                (Vec2::X * s * 0.04, k * 0.16 - 0.10)
            }
            Bit::Star => (Vec2::ZERO, self.spin + self.t * 3.0 * self.v.x.signum()),
            Bit::Feather => {
                // Like the weight of a clock, lowest in the middle. From wherever it was in that it lies down.
                let (s, _) = self.wave(2.9);
                let k = self.down.map_or(1.0, |d| smooth(0.25, 0.0, self.t - d));
                (Vec2::new(s * 0.24, s * s * 0.09) * k, 1.35 - s * 0.62 * k)
            }
            Bit::Confetti(_) => {
                let (s, k) = self.wave(5.0);
                (Vec2::X * s * 0.05, self.spin + k * 0.8)
            }
            // The tip points to where it comes from.
            Bit::Drop | Bit::Sweat => (Vec2::ZERO, (-self.v.x).atan2(-self.v.y)),
            Bit::Puff | Bit::Breath | Bit::Crumb(_) => (Vec2::ZERO, self.spin),
        }
    }
    /// `seen`: this part of the picture is on the screen.
    fn draw(&self, c: &mut Canvas, cam: &Cam, mid: Vec2, duck: Option<&Duck>, seen: Rect) {
        let (t, left, u) = (self.t, self.len - self.t, cam.unit);
        // It pops up, and fades while it gets a little smaller.
        let a = self.there();
        let grown = back_out(t / 0.22) * (0.82 + 0.18 * a);
        let turn = self.sway().1;
        // Near the edge of the picture, and of the screen on both sides and above, it fades: nothing is ever cut off.
        let edge = (mid - seen.lo).min(seen.hi - mid).min_element() - (self.reach() * self.size + 0.065) * u - 1.5;
        let whole = smooth(0.0, 0.10 * u, edge);
        let a = a * whole;
        if a <= 0.0 {
            return;
        }
        let coat = |top: u32, low: u32, edge: u32| Coat { top, low, rim: ink(edge, 0.80), wide: (u * 0.010).max(0.9), soft: (u * 0.045).max(3.0), shade: 0.30 };
        let (sin, cos) = turn.sin_cos();
        let own = move |p: Vec2| Vec2::new(p.x * cos + p.y * sin, p.y * cos - p.x * sin);
        let r = self.size * u * grown;
        match self.bit {
            Bit::Heart => {
                let r = r * 0.088;
                c.thing(mid, Vec2::splat(r * 1.3), &coat(0xFF9CB4, 0xF5527A, 0xC93A60), a, |p| {
                    let q = own(p);
                    (canvas::heart(q, r) - r * 0.20, glint(q - Vec2::new(-0.52, -0.42) * r, Vec2::new(0.26, 0.17) * r, -0.6))
                });
            }
            Bit::Star => {
                let r = r * 0.090 * (0.9 + 0.1 * self.wave(14.0).0);
                c.thing(mid, Vec2::splat(r * 1.25), &coat(0xFFE978, 0xFFAF22, 0xD27A14), a, |p| {
                    let q = own(p);
                    (canvas::star(q, r) - r * 0.10, glint(p - Vec2::new(-0.18, -0.26) * r, Vec2::new(0.20, 0.14) * r, -0.6))
                });
            }
            Bit::Drop if self.v == Vec2::ZERO => {
                // A flat ring that runs apart.
                let k = 1.0 - left / SPLASH;
                let half = Vec2::new(0.05 + 0.10 * k, 0.018 + 0.030 * k) * u * self.size;
                c.wash(mid, half.x + 2.0, |p| {
                    let d = ((p / half).length() - 1.0) * half.y;
                    (0x8CCFF7, (1.0 - k) * (1.3 - d.abs() / (u * 0.012)).clamp(0.0, 1.0))
                });
            }
            Bit::Drop | Bit::Sweat => {
                let r = r * if self.bit == Bit::Drop { 0.044 } else { 0.041 };
                c.thing(mid, Vec2::splat(r * 2.2), &coat(0xCDEEFF, 0x55B6F5, 0x2A7CC2), a, |p| {
                    let q = own(p) - Vec2::new(0.0, r * 0.5);
                    (drop(q, r, r * 0.16, r * 1.9), glint(q - Vec2::new(-0.35, -0.1) * r, Vec2::new(0.20, 0.34) * r, 0.3))
                });
            }
            Bit::Puff | Bit::Breath => {
                let (r, a) = (u * 0.10 * self.size * (0.55 + 0.75 * (t / self.len).sqrt()), whole * smooth(0.0, self.len * 0.75, left));
                let paint = |c: &mut Canvas, mid: Vec2| puff(c, mid, r, self.spin, a);
                let (Some(d), Some(p)) = (duck, self.past.get()) else { return paint(c, mid) };
                // (What opens behind the duck, like its bed, does not hide it.)
                let hidden = !p.front && [-r, 0.0, r].iter().all(|x| d.over((mid.x + x) as i32, mid.y as i32) > 250);
                let front = p.front || hidden && { let [a, b] = d.reach(cam, mid.y, r); mid.x < a - r || mid.x > b + r };
                self.past.set(Some(Past { front, ..p }));
                // (The duck may run past it later: it does not lie on its feet then either.)
                d.behind(c, cam, mid, 1.6 * r + 3.0, front, paint);
            }
            Bit::Note => {
                let rgb = TUNES[(self.spin * 100.0) as usize % 4];
                note(c, mid, r * 0.088, &coat(tint(rgb, 0.28), rgb, tint(rgb, -0.28)), a, self.spin > TAU * 0.6, own);
            }
            Bit::Zed => {
                // Cream white with a dusky line around it: it belongs to the night. It grows while it drifts away.
                let k = u * grown;
                let (w, high) = (0.031 * k, lerp(0.21, 0.36, t / self.len) * k * 0.5);
                let (h, v) = (Vec2::new(high * 0.86 - w, 0.0), Vec2::new(0.0, high - w));
                let night = Coat { rim: ink(0x3A2F4A, 0.62), wide: (u * 0.016).max(1.3), shade: 0.16, ..coat(0xFFFAEE, 0xFFF6E2, 0) };
                c.thing(mid, Vec2::splat(high * 1.25), &night, a, |p| {
                    let q = own(p);
                    (capsule(q, -h - v, h - v, w).min(capsule(q, h - v, v - h, w)).min(capsule(q, v - h, v + h, w)), 0.0)
                });
            }
            Bit::Feather => feather(c, mid, r * 0.16, &Coat { rim: ink(0xA8703F, 0.55), ..coat(0xFFFFFF, 0xFFF9F0, 0) }, a, own),
            Bit::Crumb(rgb) => {
                let r = u * 0.025 * self.size * (0.7 + 0.6 * (self.spin * 7.0).fract());
                let coat = Coat { wide: (u * 0.007).max(0.6), soft: (u * 0.025).max(2.0), ..coat(tint(rgb, 0.25), tint(rgb, -0.12), tint(rgb, -0.42)) };
                c.thing(mid, Vec2::splat(r * 1.3), &coat, a, |p| (circle(own(p) * Vec2::new(1.0, 1.25), r * (1.0 + 0.18 * (3.0 * p.y.atan2(p.x) + turn).sin())), 0.0));
            }
            Bit::Confetti(rgb) => {
                // It turns over and over while it falls: sometimes we see it from the edge.
                let flip = if self.v == Vec2::ZERO { 0.9 } else { (t * 9.0 + self.spin * 3.0).cos() };
                let half = Vec2::new(0.054, 0.036 * flip.abs().max(0.15)) * u * self.size;
                let face = if flip > 0.0 { tint(rgb, 0.12) } else { tint(rgb, -0.16) };
                let coat = Coat { wide: (u * 0.007).max(0.6), soft: (u * 0.02).max(1.5), shade: 0.2, ..coat(face, face, tint(rgb, -0.30)) };
                c.thing(mid, Vec2::splat(half.x * 1.2), &coat, a, |p| (canvas::round_box(own(p), half, half.y * 0.5), 0.0));
            }
        }
    }
}

/// Snips of paper that hang in the air for a picture, one at each of these places (duck units from the feet, y up).
pub fn still(c: &mut Canvas, cam: &Cam, colours: &[u32], at: &[Vec2]) {
    let (mut rng, all) = (Rng::new(5), Rect { lo: Vec2::splat(f32::MIN), hi: Vec2::splat(f32::MAX) });
    for (k, &p) in at.iter().enumerate() {
        let s = Speck { t: 1.0 + 0.29 * k as f32, len: 99.0, ..Speck::new(Bit::Confetti(colours[k % colours.len()]), p, &mut rng) };
        s.draw(c, cam, cam.at(p.extend(0.0)), None, all);
    }
}

/// Light on something glossy: a soft white spot, wider than high, leaning by `turn`.
fn glint(p: Vec2, half: Vec2, turn: f32) -> f32 {
    let (s, c) = turn.sin_cos();
    let q = Vec2::new(p.x * c + p.y * s, p.y * c - p.x * s) / half;
    ((1.35 - q.length()) * 2.5).clamp(0.0, 1.0) * 0.85
}

/// A small cloud: three balls in one, each time a little different; white like the duck, and warm below.
fn puff(c: &mut Canvas, mid: Vec2, r: f32, spin: f32, a: f32) {
    cloud(c, mid, r, spin, a, [MILK, 0xEDD3B2, 0xB98A5C]);
}
/// The same of something that has burnt through.
pub(crate) fn smoke(c: &mut Canvas, mid: Vec2, r: f32, spin: f32, a: f32) {
    cloud(c, mid, r, spin, a, [0xB4AAA5, 0x857A76, 0x5E5450]);
}
#[inline(never)]
fn cloud(c: &mut Canvas, mid: Vec2, r: f32, spin: f32, a: f32, [top, low, rim]: [u32; 3]) {
    let some = |k: f32| (spin * k).sin() * 0.10;
    let side = if spin > TAU * 0.5 { 1.0 } else { -1.0 };
    let balls = [(Vec2::new(-0.56 * side, 0.18 + some(3.0)), 0.40), (Vec2::new(0.02, -0.14), 0.54 + some(5.0)), (Vec2::new(0.58 * side, 0.12 + some(7.0)), 0.46)];
    let coat = Coat { top, low, rim: ink(rim, 0.60), wide: (r * 0.08).max(0.8), soft: r * 0.4, shade: 0.28 };
    c.thing(mid, Vec2::new(1.1, 0.75) * r, &coat, a * 0.95, |p| {
        let d = balls.iter().fold(f32::MAX, |d, b| melt(d, circle(p / r - b.0, b.1), 0.14)) * r;
        // Light on every ball.
        let lit = balls.iter().fold(0.0f32, |l, b| l.max(1.0 - (p / r - b.0 + Vec2::splat(b.1 * 0.35)).length() / (b.1 * 0.75)));
        (d, lit.max(0.0) * 0.8)
    });
}

/// One note, or two that hold hands. `r`: half its height.
fn note(c: &mut Canvas, mid: Vec2, r: f32, coat: &Coat, a: f32, two: bool, own: impl Fn(Vec2) -> Vec2) {
    let head = |p: Vec2| {
        // An egg that leans.
        let q = Vec2::new(p.x * 0.94 - p.y * 0.34, p.y * 0.94 + p.x * 0.34) / Vec2::new(0.42 * r, 0.32 * r);
        (q.length() - 1.0) * 0.34 * r
    };
    let w = r * 0.14;
    c.thing(mid, Vec2::splat(r * 1.35), coat, a, |p| {
        let q = own(p);
        let d = if two {
            let (l, m) = (q - Vec2::new(-0.62, 0.72) * r, q - Vec2::new(0.42, 0.58) * r);
            let (x, y) = (Vec2::new(-0.27, -0.72) * r, Vec2::new(0.77, -0.90) * r);
            let stems = capsule(q, x, Vec2::new(-0.27, 0.66) * r, w).min(capsule(q, y, Vec2::new(0.77, 0.52) * r, w));
            head(l).min(head(m)).min(stems).min(capsule(q, x + Vec2::Y * r * 0.10, y + Vec2::Y * r * 0.10, w * 1.9))
        } else {
            let top = Vec2::new(0.10, -0.92) * r;
            let stem = capsule(q, top, Vec2::new(0.10, 0.62) * r, w);
            let flag = capsule(q, top, Vec2::new(0.50, -0.52) * r, w * 1.5).min(capsule(q, Vec2::new(0.50, -0.52) * r, Vec2::new(0.54, -0.12) * r, w * 1.1));
            head(q - Vec2::new(-0.25, 0.70) * r).min(stem).min(flag)
        };
        (d, 0.0)
    });
}

/// A bit of down, `r` half as long as it is; its quill points down when it does not lean. Milk white, with a tip of
/// apricot like those of its wings.
fn feather(c: &mut Canvas, mid: Vec2, r: f32, coat: &Coat, a: f32, own: impl Fn(Vec2) -> Vec2) {
    // Bent like a small boat.
    let bent = |p: Vec2| {
        let q = own(p) / r;
        Vec2::new(q.x + 0.30 * (q.y * q.y - 0.4), q.y)
    };
    let vane = |q: Vec2| {
        // An egg that gets slim towards the quill, where the softest down sticks out in flakes.
        let q = Vec2::new(q.x.abs(), q.y);
        let flake = |y: f32, long: f32, r: f32| capsule(q, Vec2::new(0.0, y), Vec2::new(0.84 * long, y - 0.54 * long), r);
        let egg = drop(Vec2::new(q.x, -q.y - 0.58), 0.36, 0.15, 0.92);
        melt(melt(egg, flake(0.18, 0.34, 0.12), 0.08), flake(0.44, 0.26, 0.09), 0.08)
    };
    let quill = |q: Vec2| capsule(q, Vec2::new(0.0, 0.30), Vec2::new(0.0, 0.98), 0.036);
    c.thing(mid, Vec2::splat(r * 1.1), coat, a, |p| {
        let q = bent(p);
        (vane(q).min(quill(q)) * r, 0.0)
    });
    c.wash(mid, r * 1.1, |p| {
        let q = bent(p);
        let line = (0.5 - capsule(q, Vec2::new(0.0, -0.50), Vec2::new(0.0, 0.98), 0.022) * r).clamp(0.0, 1.0) * lerp(0.75, 0.30, smooth(0.5, -0.4, q.y));
        let tip = (0.5 - vane(q) * r).clamp(0.0, 1.0) * smooth(-0.15, -0.95, q.y);
        if line > tip { (0xD8955A, a * line) } else { (APRICOT, a * tip) }
    });
}

impl Fx {
    /// All that the shadow depends on, besides the duck's outline.
    pub fn under(pose: &Pose, cam: &Cam, much: f32) -> [f32; 16] {
        let (at, [f, g]) = (cam.at(Vec3::ZERO), pose.foot.map(|f| [f.at.x, f.at.y, ahead(&f)]));
        [at.x, at.y, cam.unit, cam.at(Vec3::Z).y, pose.at.x, pose.at.y, pose.yaw, pose.squash, pose.size, f[0], f[1], f[2], g[0], g[1], g[2], much]
    }

    /// The soft shade on whatever it stands on; not where the duck itself is. The higher it is, the paler and smaller. (`much`: so much
    /// of it is there, 0 to 1.)
    pub fn shadow(&self, c: &mut Canvas, body: &Canvas, pose: &Pose, cam: &Cam, much: f32) {
        let up = pose.at.y.max(0.0);
        let far = 1.0 / (1.0 + 1.7 * up);
        let wide = lerp(0.55, 1.0, far) * (1.0 + 0.6 * (1.0 - pose.squash));
        let unit = cam.unit * pose.size;
        // The more we look down on the ground, the more we see of what lies on it, and the further down its toes reach over that. The
        // shade has to look out before them. (Usually it is deeper than what lies on the ground is, or it would be a line. `down`: so
        // much more than usually we look down.)
        let sin = -cam.ahead().y;
        let down = (sin - TILT.sin()).max(0.0);
        shade(c, body, cam.at(Vec3::new(pose.at.x, 0.0, 0.0)), Vec2::new(0.80, (0.80 * sin).max(0.165)) * wide * unit, 0.21 * far * much);
        // Right under each foot it is darker, wherever the duck is turned to, as long as the foot is on the ground. (Squeezed
        // flat it stands with its feet further apart.)
        let (turn, apart) = (Quat::from_rotation_y(pose.yaw), 1.0 / pose.squash.max(0.1).sqrt());
        for (f, side) in pose.foot.iter().zip([1.0, -1.0]) {
            let high = f.at.y.max(0.0);
            let lift = (up + high * pose.size) * 7.0;
            let [stride, _] = astride(pose.yaw, side);
            let sole = |z: f32| turn * Vec3::new(side * 0.25 + f.at.x, 0.0, z + ahead(f) + stride);
            let under = |p: Vec3| cam.at(Vec3::X * pose.at.x + p * (apart * pose.size));
            shade(c, body, under(sole(0.10)), Vec2::new(0.24 * apart, 0.062 + 0.28 * down) * unit, 0.20 * much * (-lift).exp());
            // A narrow dark line where the edge of the sole that is nearest to us touches the ground: so it stands there, and
            // does not float.
            shade(c, body, under(sole(0.12) + Vec3::Z * (0.15 + 0.16 * down)), Vec2::new(0.21 * apart, 0.030 + 0.06 * down) * unit, 0.30 * much * (-5.0 * lift).exp());
        }
    }

    /// Paper that lies there moves as little as the ground does: it is drawn right after all the shades on that, and no more often.
    pub fn lying(&self, c: &mut Canvas, cam: &Cam) {
        let all = Rect { lo: Vec2::splat(f32::MIN), hi: Vec2::splat(f32::MAX) };
        for s in self.specks.iter().filter(|s| s.lies()) {
            s.draw(c, cam, cam.at(s.at.extend(NEAR)) + s.sway().0 * Vec2::new(cam.unit, -cam.unit), None, all);
        }
    }
}

/// So much further to the front than at rest is the ground under a foot: one that is lifted comes to the front. (But one that shows us its
/// sole, for the duck sits, looks as if it lay on the ground where it would be without that.)
fn ahead(foot: &Foot) -> f32 {
    foot.at.z + foot.at.y.max(0.0) * STEP * upright(foot.pitch)
}

/// A flat, round, soft shade; `body` is not painted over.
pub(crate) fn shade(c: &mut Canvas, body: &Canvas, mid: Vec2, half: Vec2, dark: f32) {
    if dark < 0.01 {
        return;
    }
    let (a, b) = ((mid - half).floor().max(Vec2::ZERO), (mid + half).ceil().max(Vec2::ZERO));
    let warm = canvas::tone(SHADE);
    let [x0, y0, x1, y1] = [a.x as usize, a.y as usize, (b.x as usize).min(c.w), (b.y as usize).min(c.h)];
    let (w, px) = (c.w, c.on([x0, y0, x1, y1]));
    for y in y0..y1 {
        let v = ((y as f32 + 0.5 - mid.y) / half.y).powi(2);
        for x in x0..x1 {
            let k = 1.0 - v - ((x as f32 + 0.5 - mid.x) / half.x).powi(2);
            let over = body.px[y * body.w + x][3];
            if k > 0.0 && over < 255 {
                // Flat at the rim and flat in the middle: no edge is to be seen.
                canvas::put(&mut px[y * w + x], warm * (dark * k * k * (1.0 - over as f32 / 255.0)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::{by_name, Act, Ctx, Flow};
    use crate::bubble::Bubble;
    use crate::pet::{Area, Pet};
    use crate::util::Now;

    const ALL: [Bit; 11] =
        [Bit::Heart, Bit::Star, Bit::Drop, Bit::Sweat, Bit::Puff, Bit::Breath, Bit::Note, Bit::Zed, Bit::Feather, Bit::Crumb(0xF2C230), Bit::Confetti(0xFF0000)];

    /// What has become a ring on the ground stays a ring until it is gone: no drop in every second picture.
    #[test]
    fn a_drop_bursts_once() {
        let (mut f, mut r) = (Fx::default(), Rng::new(3));
        f.drop(Vec2::new(0.0, 0.6), 0.1, &mut r);
        let mut rings = 0;
        while f.lively() {
            f.step(1.0 / 60.0);
            if let Some(s) = f.specks.first() {
                assert!(rings == 0 || s.v == Vec2::ZERO, "after {rings} pictures of a ring it falls again");
                rings += (s.v == Vec2::ZERO) as usize;
            }
        }
        assert!(rings >= (0.9 * SPLASH * 60.0) as usize, "a ring for {rings} pictures only");
    }

    /// It sails down, swinging, and comes to lie: in no picture is it all at once somewhere else, or turned in another way.
    #[test]
    fn down_that_has_come_down_lies_still() {
        for seed in 0..40 {
            let mut f = Fx::default();
            f.pop(Bit::Feather, Vec2::new(0.1, 0.22), &mut Rng::new(seed));
            let (mut was, mut rests) = (None::<(Vec2, f32)>, 0);
            while f.lively() {
                f.step(1.0 / 60.0);
                let Some(s) = f.specks.first() else { break };
                let (off, turn) = s.sway();
                let now = (s.at + off, turn);
                if let Some(was) = was {
                    let (far, by) = (now.0.distance(was.0), (now.1 - was.1).abs());
                    assert!(far < 0.03 && by < 0.08, "seed {seed}: {far:.3} further and {by:.2} round in one picture, after {:.2} s", s.t);
                    rests += (far == 0.0) as usize;
                }
                was = Some(now);
            }
            assert!(rests >= 20, "seed {seed}: it lay there for {rests} pictures only");
        }
    }

    #[test]
    fn everything_passes() {
        let (mut f, mut r) = (Fx::default(), Rng::new(1));
        for i in 0..300 {
            f.pop(ALL[i % ALL.len()], Vec2::new(0.0, 1.0), &mut r);
        }
        assert!(f.specks.len() <= MOST);
        let cam = Cam::new(60.0, 100.0, 60.0, 0.1);
        let mut c = Canvas::new(120, 110);
        for i in 0..60 {
            f.step(0.1);
            if i % 5 == 0 {
                f.draw(&mut c, &cam);
            }
        }
        assert!(!f.lively());
    }

    #[test]
    fn nothing_is_cut_into_a_square() {
        let cam = Cam::new(150.0, 200.0, 100.0, 0.1);
        for (i, bit) in ALL.into_iter().enumerate() {
            let mut f = Fx::default();
            f.pop(bit, Vec2::new(0.0, 0.8), &mut Rng::new(i as u64));
            while f.lively() {
                f.step(0.07);
                let mut c = Canvas::new(300, 300);
                f.draw(&mut c, &cam);
                // The ring of a splash is thin and has no shade around it.
                if f.specks.first().is_none_or(|s| s.bit == Bit::Drop && s.v == Vec2::ZERO) {
                    continue;
                }
                let on: Vec<(usize, usize, u8)> = c.px.iter().enumerate().filter(|(_, p)| p[3] > 0).map(|(i, p)| (i % 300, i / 300, p[3])).collect();
                let ends = |k: fn(&(usize, usize, u8)) -> usize| (on.iter().map(k).min(), on.iter().map(k).max());
                let (x, y) = (ends(|p| p.0), ends(|p| p.1));
                let edge = on.iter().filter(|p| [x.0, x.1].contains(&Some(p.0)) || [y.0, y.1].contains(&Some(p.1)));
                let most = edge.map(|p| p.2).max().unwrap_or(0);
                assert!(most < 40, "{bit:?} ends at once: {most}");
            }
        }
    }

    #[test]
    fn nothing_is_cut_by_the_edge_of_the_screen() {
        // It stands close to the left edge, to the right one, or below the upper one: a phone leaves it that little room.
        let mut bad = vec![];
        for (k, (spot, at)) in [([1.08, 700.0], [-0.98, 1.05]), ([-1.08, 700.0], [0.98, 1.05]), ([9.0, 1.9], [0.7, 1.75])].map(|(a, b)| (Vec2::from(a), Vec2::from(b))).into_iter().enumerate() {
            for (i, bit) in ALL.into_iter().enumerate() {
                let (mut p, now) = pet();
                let u = p.unit();
                p.spot = Vec2::new(if spot.x < 0.0 { 1920.0 + spot.x * u } else { spot.x * u }, if spot.y < 9.0 { spot.y * u } else { spot.y });
                p.home = p.spot;
                p.frame();
                let mut rng = Rng::new((i + 20 * k) as u64);
                (0..3).for_each(|_| p.fx.pop(bit, at, &mut rng));
                let (mut most, mut seen) = (0, 0);
                while p.fx.lively() {
                    p.tick(1.0 / 30.0, now);
                    let low = (p.spot.y - 0.3 * u) as i32;
                    let f = p.frame();
                    // What of it is on the last line of the screen. (Its own shade lies on the ground.)
                    for (n, q) in f.air.px.iter().enumerate() {
                        let (x, y) = (f.x + (n % f.air.w) as i32, f.y + (n / f.air.w) as i32);
                        if y < low {
                            seen += (q[3] > 128) as usize;
                            most = if [x == 0, x == 1919, y == 0][k] { most.max(q[3]) } else { most };
                        }
                    }
                }
                println!("{bit:?} at edge {k}: {most} on its last line, {seen} pixels in all");
                if most >= 40 {
                    bad.push(format!("{bit:?} at edge {k}: {most}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    fn pet() -> (Pet, Now) {
        let now = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut p = Pet::new(7, now);
        (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }], Vec2::new(960.0, 700.0));
        p.home = p.spot;
        p.settings.talk = false;
        (p, now)
    }

    #[test]
    fn dust_comes_out_from_behind_it() {
        // It lands on both feet; slides, and brakes with its heels; and a board is put down before it.
        for (name, with, from, to) in [("react", "wing:1", 1.17, 1.75), ("hello", "late", 1.0, 1.6), ("sign", "0", 1.45, 1.9)] {
            let (mut p, now) = pet();
            p.play(by_name(name, with).unwrap(), 0.0);
            let (mut seen, mut on) = (0, 0);
            for i in 0..(to * 60.0) as usize {
                p.tick(1.0 / 60.0, now);
                if i as f32 / 60.0 < from || i % 3 > 0 {
                    continue;
                }
                let f = p.frame();
                // Milk white: neither the shade on the ground nor the duck, whose picture that is.
                let light = |q: &[u8; 4]| q[3] > 60 && q[2] as u32 * 255 > 200 * q[3] as u32;
                for (a, b) in f.air.px.iter().zip(&f.body.px).filter(|(a, _)| light(a)) {
                    seen += 1;
                    on += (b[3] > 250 && a[3] > 60) as usize;
                }
            }
            assert!(seen > 400 && on == 0, "{name} {with}: of {seen} pixels {on} lie on it");
        }
    }

    #[test]
    fn its_breath_comes_out_of_its_beak() {
        // It sighs with a butterfly on its beak; sneezes; and lets the air out of its cheeks, beside its beak. So far from where that
        // was then the cloud may be when it comes, and at most (duck units).
        let mut bad = vec![];
        for (name, with, from, to, near) in [("big", "butterfly", 7.0, 9.3, [0.15, 0.45]), ("big", "butterfly", 9.3, 11.0, [0.15, 0.45]), ("react", "cheek:1", 0.5, 1.9, [0.6, 0.95])] {
            for seed in 0..6 {
                let (mut p, now) = pet();
                p.rng = Rng::new(seed);
                p.play(by_name(name, with).unwrap(), 0.0);
                let (mut seen, mut first, mut far) = (0, None, 0.0f32);
                for i in 0..(to * 60.0) as usize {
                    p.tick(1.0 / 60.0, now);
                    if (i as f32) < from * 60.0 || i % 2 > 0 || p.fx.specks.is_empty() {
                        continue;
                    }
                    // The same picture without it tells where it is.
                    let breath = p.frame().air.clone();
                    let all = std::mem::take(&mut p.fx);
                    let (bare, w) = (p.frame().air.clone(), breath.w);
                    p.fx = all;
                    let on: Vec<Vec2> = breath.px.iter().zip(&bare.px).enumerate().filter(|(_, (a, b))| a[3].abs_diff(b[3]) > 40).map(|(k, _)| Vec2::new((k % w) as f32, (k / w) as f32)).collect();
                    if on.len() > 20 {
                        let mid = p.corner() + on.iter().sum::<Vec2>() / on.len() as f32;
                        let (beak, came) = *first.get_or_insert_with(|| {
                            let beak = p.desk_cam().at(Rig::place(&p.pose, look::NODES[Node::Beak as usize].0));
                            (beak, mid.distance(beak) / p.unit())
                        });
                        (seen, far) = (seen + on.len(), far.max(mid.distance(beak) / p.unit()).max(came));
                    }
                }
                let what = format!("{name} {with}, {seed}: {seen} pixels, {:.2} from its beak at first, then up to {far:.2}", first.map_or(f32::MAX, |f| f.1));
                println!("{what}");
                if seen < 3000 || first.is_none_or(|f| f.1 > near[0]) || far > near[1] {
                    bad.push(what);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn dust_of_other_things_stays_with_them() {
        // Its bed folds up and vanishes; an egg beside it bursts.
        for (name, with, to, most) in [("sleep", "morning", 8.0, 0.7), ("brood", "3", 17.0, 0.2)] {
            let (mut p, now) = pet();
            p.play(by_name(name, with).unwrap(), 0.0);
            let (mut all, mut seen, mut far) = (0, 0, 0.0f32);
            for i in 0..(to * 60.0) as usize {
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                if i % 3 > 0 || !p.fx.specks.iter().any(|s| s.bit == Bit::Puff) {
                    continue;
                }
                let f = p.frame();
                let light = |q: &[u8; 4]| q[3] > 60 && q[2] as u32 * 255 > 200 * q[3] as u32;
                seen += f.air.px.iter().zip(&f.body.px).filter(|(a, b)| light(a) && b[3] > 250).count();
                for s in p.fx.specks.iter().filter(|s| s.bit == Bit::Puff) {
                    all += 1;
                    far = far.max(s.past.get().map_or(f32::MAX, |p| p.off.length()));
                }
            }
            assert!(all > 20 && seen > 200 && far < most, "{name}: {all} times a cloud, {seen} pixels before something, {far} away");
        }
    }

    #[test]
    fn dust_does_not_lie_on_it_when_it_runs_past() {
        // It lands, and is off after the next snack at once; and an egg bursts beside it.
        for (name, with, seed, to) in [("catch", "itself", 1, 40.0), ("catch", "itself", 2, 40.0), ("brood", "3", 7, 17.0)] {
            let (mut p, now) = pet();
            p.rng = Rng::new(seed);
            p.play(by_name(name, with).unwrap(), 0.0);
            let (mut seen, mut on) = (0, 0);
            for i in 0..(to * 60.0) as usize {
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                if i % 4 > 0 || !p.fx.specks.iter().any(|s| s.bit == Bit::Puff) {
                    continue;
                }
                // The same picture without its dust tells where that is.
                let dusty = p.frame().air.clone();
                let all = p.fx.clone();
                p.fx.specks.retain(|s| s.bit != Bit::Puff);
                let (bare, w) = (p.frame().air.clone(), dusty.w);
                p.fx = all;
                for (k, _) in dusty.px.iter().zip(&bare.px).enumerate().filter(|(_, (a, b))| a[3].abs_diff(b[3]) > 40) {
                    seen += 1;
                    on += p.rig.pick((k % w) as f32 + 0.5, (k / w) as f32 + 0.5).is_some() as usize;
                }
            }
            assert!(seen > 400 && on == 0, "{name} {with}, {seed}: of {seen} pixels {on} lie on it");
        }
    }

    #[test]
    fn stars_and_down_do_not_fly_before_its_eyes_and_its_beak() {
        // It hits the wall on its right, on its left, with its head; something falls on it; a feather comes loose here or there.
        for (bit, at) in [
            (Bit::Star, Vec2::new(0.6, 1.2)), (Bit::Star, Vec2::new(-0.6, 1.2)), (Bit::Star, Vec2::new(0.0, 1.8)), (Bit::Star, Vec2::new(0.1, 1.9)),
            (Bit::Feather, Vec2::new(0.55, 1.39)), (Bit::Feather, Vec2::new(-0.55, 1.39)), (Bit::Feather, Vec2::new(0.05, 1.87)),
        ] {
            let (mut p, now) = pet();
            // (It has been here for a while, and nothing big is due: it stands there.)
            p.memory.born = 1.0;
            p.begin();
            let (mut seen, mut hit) = (0, 0);
            for seed in 0..12 {
                p.fx = Fx::default();
                for _ in 0..if bit == Bit::Star { 4 } else { 1 } {
                    p.fx.pop(bit, at, &mut Rng::new(seed));
                }
                while p.fx.lively() {
                    for _ in 0..3 {
                        p.tick(1.0 / 60.0, now);
                    }
                    let air = p.frame().air.clone();
                    // Where its eyes and its beak are.
                    let (cam, corner, [x, y]) = (p.desk_cam(), p.corner(), crate::look::EYE);
                    let spot = |x: f32, y: f32, z: f32, half: Vec2| (cam.at(crate::rig::Rig::place(&p.pose, Vec3::new(x, y, z))) - corner, half * cam.unit);
                    let spots = [spot(x, y, 0.55, Vec2::new(0.13, 0.17)), spot(-x, y, 0.55, Vec2::new(0.13, 0.17)), spot(0.0, 1.11, 0.84, Vec2::new(0.22, 0.10))];
                    for (i, _) in air.px.iter().enumerate().filter(|(_, q)| q[3] > 60) {
                        let q = Vec2::new((i % air.w) as f32, (i / air.w) as f32);
                        seen += 1;
                        hit += spots.iter().any(|(at, half)| ((q - *at) / *half).length() < 1.0) as usize;
                    }
                }
            }
            assert!(seen > 20_000 && hit == 0, "{bit:?} from {at}: {hit} of {seen} pixels");
        }
    }

    #[test]
    fn where_it_vanishes_stars_fly_their_own_way() {
        let (mut body, rig, cam) = (Canvas::new(300, 300), Rig::new(), Cam::new(150.0, 250.0, 100.0, crate::rig::TILT));
        body.px.fill([255; 4]);
        for (size, own) in [(1.0, false), (0.15, true)] {
            let duck = Duck::of(&body, &rig, &Pose { size, ..Pose::default() }, &Soft::default(), &cam);
            for seed in 0..20 {
                let past = Speck::new(Bit::Star, Vec2::new(0.12, 1.2 * size + 0.3), &mut Rng::new(seed)).finds(&cam, &duck);
                assert!((past.off == Vec2::ZERO) == own, "{size}, {seed}: {past:?}");
            }
        }
    }

    #[test]
    fn hearts_that_are_popped_one_by_one_do_not_touch() {
        for (bit, every) in [(Bit::Heart, 10), (Bit::Note, 15)] {
            let (mut near, mut all) = (0, 0);
            for seed in 0..40 {
                let (mut f, mut rng) = (Fx::default(), Rng::new(seed));
                for k in 0..200 {
                    if k % every == 0 && k < 90 {
                        f.pop(bit, Vec2::new(rng.range(-0.3, 0.3), 1.9), &mut rng);
                    }
                    f.step(1.0 / 60.0);
                    let seen: Vec<&Speck> = f.specks.iter().filter(|s| s.t > 0.1 && s.len - s.t > 0.2).collect();
                    for (i, a) in seen.iter().enumerate() {
                        for b in &seen[..i] {
                            all += 1;
                            near += (a.at.distance(b.at) < 0.10 * (a.size + b.size)) as usize;
                        }
                    }
                }
            }
            assert!(all > 10_000 && near * 100 < all, "{bit:?}: {near} of {all}");
        }
    }

    /// It whistles to one side: what comes out of its beak there flies on to that side, however many notes there are. None goes back
    /// over its face, and they do not touch each other, either.
    #[test]
    fn notes_fly_away_from_the_beak_they_come_out_of() {
        let (mut close, mut all) = (0, 0);
        for (seed, side) in (0..40).flat_map(|s| [(s, -1.0), (s, 1.0)]) {
            let (mut f, mut rng) = (Fx::default(), Rng::new(seed));
            for k in 0..240 {
                if k % 15 == 0 && k < 90 {
                    f.pop(Bit::Note, Vec2::new(side * 0.78, 1.32), &mut rng);
                }
                f.step(1.0 / 60.0);
                let near = f.specks.iter().map(|s| s.at.x * side).fold(f32::MAX, f32::min);
                assert!(near > 0.76, "seed {seed}: a note that has come out at {:.2} is at {:.2}", side * 0.78, side * near);
                let seen: Vec<&Speck> = f.specks.iter().filter(|s| s.t > 0.1 && s.len - s.t > 0.2).collect();
                for (i, a) in seen.iter().enumerate() {
                    all += i;
                    close += seen[..i].iter().filter(|b| a.at.distance(b.at) < 0.10 * (a.size + b.size)).count();
                }
            }
        }
        assert!(all > 10_000 && close * 100 < all, "{close} of {all} pairs touch");
    }

    #[test]
    fn hearts_beside_a_bubble_push_each_other_aside() {
        // Words and hearts come at once, and the duck stands still, or hops so high meanwhile, and the bubble with it.
        let long = "今天的风是橘子味的，你闻到了没有呀";
        for (u, words, hop) in [(74.0, "嘎！", 0.0), (74.0, long, 0.35), (100.0, "去摇绳子吗？", 0.0), (100.0, "去摇绳子吗？", 0.8), (100.0, long, 0.35), (134.0, long, 0.0)] {
            let (mut c, cam) = (Canvas::new((3.5 * u) as usize, (3.85 * u) as usize), Cam::new(1.75 * u, 3.4 * u, u, 0.21));
            let (mut all, mut touch, mut hidden, mut step) = (0, 0, 0, 0.0f32);
            for seed in 0..15 {
                let (mut b, mut f) = (Bubble::default(), Fx::default());
                b.say(words);
                f.hearts(3 + seed % 4, Vec2::new(0.0, 1.95), &mut Rng::new(seed as u64));
                let mut before: Vec<(f32, Vec2)> = Vec::new();
                for k in 0..999 {
                    let o = bubble::around(&c);
                    let seen: Vec<(&Speck, Vec2)> = f.places(&cam, &o, None).into_iter().filter(|(s, _)| s.there() > 0.7).collect();
                    for (i, (s, p)) in seen.iter().enumerate() {
                        // It takes them a moment to get out of the way of a bubble that pops up.
                        if let Some(b) = o.bubble.filter(|_| k > 24) {
                            let half = 0.09 * s.size * u;
                            hidden += Rect { lo: b.lo - half, hi: b.hi + half }.holds(*p) as usize;
                        }
                        all += i;
                        touch += seen[..i].iter().filter(|(r, q)| p.distance(*q) < 0.105 * (s.size + r.size) * u).count();
                        step = before.iter().filter(|b| b.0 == s.spin).fold(step, |m, b| m.max(p.distance(b.1) / u));
                    }
                    before = seen.iter().map(|(s, p)| (s.spin, *p)).collect();
                    b.draw(&mut c, &cam, 2.05 + hop * (k as f32 * 0.1).sin().max(0.0), 1.0);
                    b.step(1.0 / 60.0);
                    f.step(1.0 / 60.0);
                    if !f.lively() {
                        break;
                    }
                }
            }
            // While a bubble comes down on them they may brush against each other. But none jumps.
            let few = if hop > 0.0 { all / 50 } else { all / 1000 };
            assert!(all > 5000 && touch < few && hidden * 1000 < all && step < 0.08, "{words} at {u}, hop {hop}: of {all} pairs {touch} touch, {hidden} are hidden, one goes {step} at once");
        }
    }

    #[test]
    fn hearts_come_one_after_the_other_and_side_by_side() {
        for n in 1..=8 {
            let mut f = Fx::default();
            f.hearts(n, Vec2::new(0.0, 1.9), &mut Rng::new(n as u64));
            let mut when: Vec<i32> = f.specks.iter().map(|s| (s.t * 1000.0).round() as i32).collect();
            when.sort();
            assert!(when.len() == n && when[n - 1] == 0 && when.windows(2).all(|w| w[1] - w[0] > 90), "{when:?}");
            for w in f.specks.windows(2) {
                assert!(w[1].at.x - w[0].at.x > 0.17);
            }
        }
    }

    /// The scene they come from is over, and its picture was larger. What still flies up there keeps the sky, what is out on one side keeps
    /// that side; dust at its feet keeps nothing, and neither does anything that has passed.
    #[test]
    fn what_still_flies_keeps_the_side_it_flies_on() {
        let (had, now) = (Room { left: 3.2, right: 3.4, up: 4.6, down: 0.7 }, Room::default());
        for (bit, at, keeps) in [
            (Bit::Heart, Vec2::new(0.0, 3.3), [0.0, 0.0, had.up, 0.0]),
            (Bit::Star, Vec2::new(-2.4, 1.2), [had.left, 0.0, 0.0, 0.0]),
            (Bit::Confetti(0xFF0000), Vec2::new(2.2, 3.4), [0.0, had.right, had.up, 0.0]),
            (Bit::Puff, Vec2::new(0.3, 0.1), [0.0; 4]),
        ] {
            let mut f = Fx::default();
            f.pop(bit, at, &mut Rng::new(2));
            let kept = |f: &Fx| { let r = f.holds(had, now); [r.left, r.right, r.up, r.down] };
            assert_eq!(kept(&f), keeps, "{bit:?} at {at}");
            while f.lively() { f.step(1.0 / 60.0) }
            assert_eq!(kept(&f), [0.0; 4], "{bit:?} has passed");
        }
    }

    #[test]
    fn the_shade_gets_paler_and_smaller_with_height() {
        let body = Canvas::new(300, 100);
        let cam = Cam::new(150.0, 60.0, 100.0, 0.1);
        let mut last = u32::MAX;
        for y in [0.0, 0.3, 1.0, 2.0] {
            let mut c = Canvas::new(300, 100);
            Fx::default().shadow(&mut c, &body, &Pose { at: Vec2::new(0.0, y), ..Pose::default() }, &cam, 1.0);
            let sum = c.px.iter().map(|p| p[3] as u32).sum();
            assert!(sum > 0 && sum < last);
            last = sum;
        }
    }

    /// The ground is dark right under a foot. One that is lifted is out there before the belly; but one that shows us its sole, for the
    /// duck sits, lies on the ground, and its shade is not somewhere before that.
    #[test]
    fn a_foot_is_right_above_its_shade() {
        let (body, cam) = (Canvas::new(400, 200), Cam::new(200.0, 100.0, 100.0, TILT));
        // The row of the picture that is in the middle of what its feet add to the shade.
        let row = |foot: Foot| {
            let [with, without] = [foot, Foot { at: foot.at + Vec3::X * 50.0, ..foot }].map(|f| {
                let mut c = Canvas::new(400, 200);
                Fx::default().shadow(&mut c, &body, &Pose { foot: [f; 2], ..Pose::default() }, &cam, 1.0);
                c
            });
            let dark = |k: usize| with.px[k][3] as f32 - without.px[k][3] as f32;
            let all = 0..with.px.len();
            all.clone().map(|k| dark(k) * (k / 400) as f32).sum::<f32>() / all.map(dark).sum::<f32>()
        };
        let sole = Foot { at: Vec3::new(0.17, 0.15, 0.46), pitch: 1.25, ..Foot::default() };
        let sits = row(sole) - row(Foot { at: sole.at * Vec3::new(1.0, 0.0, 1.0), ..sole });
        let steps = row(Foot { at: Vec3::Y * 0.10, ..Foot::default() }) - row(Foot::default());
        assert!(sits.abs() < 2.0 && steps > 2.0, "sitting its shade is {sits:.1} pixels before its foot, and that of a lifted foot {steps:.1} further than when it stands");
    }

    /// It stands there, and we look down on it by so much.
    struct Seen(f32);
    impl Act for Seen {
        fn name(&self) -> &'static str {
            "seen"
        }
        fn step(&mut self, _: &mut Ctx) -> Flow {
            Flow::Stay
        }
        fn tilt(&self) -> f32 {
            self.0
        }
    }

    /// Before its toes the ground is dark, however far we look down on it: it stands there, and is not stuck to the glass.
    #[test]
    fn its_toes_stand_on_their_shade_from_wherever_we_look() {
        let dark = |tilt: f32| {
            let (mut p, now) = pet();
            p.play(Box::new(Seen(tilt)), 0.0);
            (0..30).for_each(|_| p.tick(1.0 / 60.0, now));
            p.frame();
            let feet = p.feet().map(|q| q - p.corner());
            let f = p.frame();
            feet.map(|q| {
                let column = |c: &Canvas, y: usize| c.px[y * c.w + q.x as usize][3] as f32;
                let toe = (0..f.body.h).rev().find(|y| column(f.body, *y) > 128.0).unwrap();
                (1..=4).map(|d| column(f.air, toe + d)).sum::<f32>() / 4.0
            })
        };
        let usual = dark(TILT);
        let all = [0.15, 0.21, 0.30, 0.40, 0.45, 0.50].map(|tilt| (tilt, dark(tilt)));
        assert!(all.iter().all(|(_, now)| (0..2).all(|i| now[i] > 0.6 * usual[i])), "the shade before its toes is usually {usual:.1?}, and seen from higher up {all:.1?}");
    }

    #[test]
    fn no_heart_hides_behind_the_bubble_or_a_board() {
        // In a picture of its own, at the edges of the screen, and on the stage of a game.
        for (u, wide, edge) in [(74.0, 1.75, [9.0; 3]), (100.0, 1.75, [9.0; 3]), (134.0, 1.75, [9.0; 3]), (100.0, 1.75, [0.8, 9.0, 9.0]), (100.0, 1.75, [9.0, 2.1, 0.8]), (74.0, 3.25, [9.0; 3])] {
            for words in ["嘎！", "上一个纪录，辛苦它了。", "今天的风是橘子味的，你闻到了没有呀"] {
                let mut b = Bubble::default();
                b.say(words);
                b.step(1.0);
                let feet = Vec2::new(wide, 3.4) * u;
                b.within(feet.x - edge[0] * u, feet.y - edge[1] * u, feet.x + edge[2] * u);
                let cam = Cam::new(feet.x, feet.y, u, 0.21);
                let board = if wide > 3.0 { Rect::around(feet - Vec2::Y * 2.95 * u, Vec2::new(1.1, 0.4) * u) } else { Rect::around(Vec2::splat(-9.0), Vec2::ZERO) };
                let (mut talk, mut air) = (Canvas::new((2.0 * wide * u) as usize, (3.85 * u) as usize), Canvas::default());
                bubble::keep_clear(board);
                b.draw(&mut talk, &cam, 2.05, 1.0);
                let mut f = Fx::default();
                f.hearts(6, Vec2::new(0.0, 1.95), &mut Rng::new(3));
                let mut seen = 0;
                while f.lively() {
                    air.clear(talk.w, talk.h);
                    talk.clear(talk.w, talk.h);
                    bubble::keep_clear(board);
                    f.draw(&mut air, &cam);
                    b.draw(&mut talk, &cam, 2.05, 1.0);
                    // Shades may meet.
                    let hit = |i: usize| talk.px[i][3] > 128 || board.holds(Vec2::new((i % talk.w) as f32, (i / talk.w) as f32));
                    let both = (0..air.px.len()).filter(|&i| air.px[i][3] > 128 && hit(i)).count();
                    assert!(both == 0, "{words} at {u}, {wide}, {edge:?}: {both} pixels");
                    seen += air.px.iter().filter(|p| p[3] > 128).count();
                    f.step(0.05);
                }
                assert!(seen > 500);
            }
        }
    }
}
