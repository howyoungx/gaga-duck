//! The small weather of a sad duck: a cloud over its head, a little rain, a puddle with rings; and the wet prints of its
//! feet. Flat paintings that clicks go through. It belongs to the pet and not to an act, because it must not vanish when
//! an act is cut short: acts say in every step what they want (`want`), and when nobody does it clears up by itself.
use super::Room;
use crate::canvas::{drop as toe, melt, Canvas};
use crate::rig::Cam;
use crate::util::{glide, lerp, smooth, Rng};
use glam::{Vec2, Vec3};
use std::cell::{Ref, RefCell};

/// The weather an act wants. Places are on the stage: duck units from the spot it stands on, y up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    /// 0 none; 0.4 small and pale; 1 full and grey.
    pub cloud: f32,
    /// Its middle. It drifts there slowly.
    pub over: Vec2,
    /// Drops in a second.
    pub rain: f32,
    /// How big the puddle is, 0 to 1, and where its middle lies (sideways) when it forms. Water does not slide: after
    /// that it stays where it is.
    pub pool: f32,
    pub pool_x: f32,
}

struct Drop {
    at: Vec2,
    /// Height of the ground where it lands.
    ground: f32,
    /// In front of the duck; the others fall behind it.
    near: bool,
}
struct Ring {
    at: Vec2,
    size: f32,
    t: f32,
}
/// `at`: the ball of the foot.
struct Print {
    at: Vec2,
    yaw: f32,
    wet: f32,
    t: f32,
    cast: RefCell<Cast>,
}
/// How a print covers the pixels around it. It lies still, so that is worked out once and kept.
#[derive(Default)]
struct Cast {
    /// For a duck so large, and for a print so far beside the corner of its pixel.
    key: Vec3,
    /// From that pixel to its first column and row; how many columns.
    from: [i32; 2],
    wide: usize,
    /// How much of each pixel its toes cover, and its web.
    cover: Vec<[u8; 2]>,
}

#[derive(Default)]
pub struct Weather {
    want: Option<Sky>,
    /// Nobody wants it any more: it clears up.
    clears: bool,
    cloud: f32,
    over: Vec2,
    pool: f32,
    pool_at: Vec2,
    /// Until the next drop: 1 is the time between two of them.
    due: f32,
    drops: Vec<Drop>,
    /// Where drops have met the puddle in the last step, -1 to 1 (see `Ctx::drips`).
    pub landed: Vec<f32>,
    rings: Vec<Ring>,
    prints: Vec<Print>,
    /// They dry within a moment: the hours they come from have not been, or are over all at once.
    dries: bool,
    t: f32,
    /// Where the duck stood in the last step, on the desktop.
    spot: Option<Vec2>,
}

/// The puddle's half width; how flat round things on the ground look; how far in front of the feet its middle is.
const POOL: f32 = 0.98;
pub const FLAT: f32 = 0.185;
const FORE: f32 = -0.115;
/// So much of the screen it needs below the feet, at its biggest.
pub const BELOW: f32 = POOL * FLAT - FORE + 0.03;
const FALL: f32 = 2.7;
const RING: f32 = 1.25;
/// A print dries within so many seconds.
const DRY: f32 = 150.0;
/// How long a print is, and how flat it looks: rather more from above than the puddle, or nobody would know it for a webbed
/// foot. The ball of the foot is so far from its heel. In one colour, dark enough for white paper and not too bright for the
/// night: toes press harder than the web between them.
const LONG: f32 = 0.28;
const DEEP: f32 = 0.58;
const BALL: f32 = 0.86;
const WET: u32 = 0x5E9AC4;
const TOES: f32 = 0.58;
const WEB: f32 = 0.40;
/// A foot that comes down so close to an older print (duck units on the ground) steps on that: only the new one is left.
const AGAIN: f32 = 0.17;
/// The cloud: middle and size of its puffs, y up.
const PUFFS: [(Vec2, f32); 6] = [
    (Vec2::new(0.02, 0.04), 0.27),
    (Vec2::new(-0.29, -0.04), 0.20),
    (Vec2::new(0.31, -0.05), 0.185),
    (Vec2::new(-0.13, 0.14), 0.19),
    (Vec2::new(0.17, 0.12), 0.165),
    (Vec2::new(0.03, -0.09), 0.23),
];

impl Weather {
    pub fn want(&mut self, s: Sky) {
        self.want = Some(s);
    }
    /// A foot has just stood here (y: nearer to us is lower), pointing this way (as `Pose::yaw`), so wet (0 to 1).
    pub fn print(&mut self, at: Vec2, yaw: f32, wet: f32) {
        self.prints.retain(|p| ((p.at - at) / Vec2::new(1.0, DEEP)).length() > AGAIN);
        if self.prints.len() > 40 {
            self.prints.remove(0);
        }
        self.prints.push(Print { at, yaw, wet, t: 0.0, cast: RefCell::default() });
    }
    /// Whatever has made those prints has never been, or was long ago: somebody has turned the clock.
    pub fn dry(&mut self) {
        self.dries = true;
    }
    /// A ring on the water, as if something had touched it there.
    pub fn touch(&mut self, x: f32) {
        self.rings.push(Ring { at: Vec2::new(x, self.pool_at.y), size: 1.3, t: 0.0 });
    }

    /// `spot`, `unit`: where the duck stands on the desktop now, and how big it is there.
    pub fn step(&mut self, dt: f32, spot: Vec2, unit: f32, rng: &mut Rng) {
        self.t += dt;
        let d = (self.spot.replace(spot).unwrap_or(spot) - spot) / unit;
        self.move_by(Vec2::new(d.x, -d.y));
        let asked = self.want.is_some();
        self.clears = !asked;
        let w = self.want.take().unwrap_or(Sky { over: self.over, pool_x: self.pool_at.x, ..Sky::default() });
        let up = |now: f32, goal: f32, rise: f32, fall: f32| if goal > now { rise } else if asked { fall } else { 0.16 };
        if self.cloud < 0.01 {
            self.over = w.over + Vec2::new(0.0, 0.18);
        }
        let half = up(self.cloud, w.cloud, 0.7, 0.8);
        glide(&mut self.cloud, w.cloud, half, dt);
        glide(&mut self.over.x, w.over.x, 0.32, dt);
        glide(&mut self.over.y, w.over.y, 0.28, dt);
        // The duck has left its puddle: that one dries up, and a new one forms where it is now.
        let left = (self.pool_at - Vec2::new(w.pool_x, FORE)).length() > 0.9;
        if self.pool < 0.01 {
            self.pool_at = Vec2::new(w.pool_x, FORE);
        }
        let goal = if left { 0.0 } else { w.pool };
        let half = if left { 0.12 } else { up(self.pool, goal, 1.1, 1.0) };
        glide(&mut self.pool, goal, half, dt);
        for v in [&mut self.cloud, &mut self.pool] {
            if *v < 0.004 {
                *v = 0.0;
            }
        }
        if self.cloud > 0.25 && w.rain > 0.0 {
            self.due -= dt * w.rain;
            while self.due < 0.0 {
                self.due += rng.range(0.5, 1.5);
                self.fall(rng);
            }
        }
        for o in &mut self.drops {
            o.at.y -= FALL * dt;
        }
        let (rings, pool, landed, mid) = (&mut self.rings, self.pool, &mut self.landed, self.pool_at.x);
        landed.clear();
        self.drops.retain(|o| {
            let falls = o.at.y > o.ground;
            if !falls && o.near && pool > 0.25 {
                rings.push(Ring { at: Vec2::new(o.at.x, o.ground), size: rng.range(0.75, 1.15), t: 0.0 });
                landed.push(((o.at.x - mid) / POOL).clamp(-1.0, 1.0));
            }
            falls
        });
        for r in &mut self.rings {
            r.t += dt;
        }
        self.rings.retain(|r| r.t < RING);
        for p in &mut self.prints {
            p.t += if self.dries { dt * DRY } else { dt };
        }
        self.prints.retain(|p| p.t < DRY * p.wet && p.at.x.abs() < 6.0 && p.at.y.abs() < 0.6);
        self.dries &= !self.prints.is_empty();
        // Out of sight: nobody sees it dry up. (When the duck is lifted off it, that is soon: it gets smaller on the way there.)
        if self.pool_at.x.abs() > 6.0 {
            self.pool = 0.0;
        }
        self.pool = self.pool.min(smooth(0.6, 0.15, (self.pool_at.y - FORE).abs()));
    }
    /// The duck went the other way: what lies on the desktop stays there.
    fn move_by(&mut self, d: Vec2) {
        if d.length() > 1.5 {
            // It is somewhere else all at once: the cloud does not sail after it over the whole desktop.
            self.cloud = 0.0;
            self.drops.clear();
        }
        self.over += d;
        self.pool_at += d;
        for o in &mut self.drops {
            o.at += d;
            o.ground += d.y;
        }
        self.rings.iter_mut().for_each(|o| o.at += d);
        self.prints.iter_mut().for_each(|o| o.at += d);
    }
    fn fall(&mut self, rng: &mut Rng) {
        let x = self.over.x + rng.range(-0.44, 0.44) * self.wide();
        let near = rng.chance(0.62);
        let q = ((x - self.pool_at.x) / POOL).clamp(-0.9, 0.9);
        let ground = if near { self.pool_at.y + rng.range(-0.75, 0.6) * (1.0 - q * q).sqrt() * POOL * FLAT } else { 0.05 };
        self.drops.push(Drop { at: Vec2::new(x, self.over.y - 0.16 * self.wide()), ground, near });
    }
    fn wide(&self) -> f32 {
        0.60 + 0.40 * self.cloud
    }

    fn rings(&self) -> bool {
        !self.rings.is_empty() || !self.drops.is_empty()
    }
    /// Frames per second it wants.
    pub fn pace(&self) -> f32 {
        let changing = self.want.is_none() && self.cloud + self.pool > 0.0;
        if self.rings() || changing || self.dries { 30.0 } else { 0.0 }
    }
    /// The picture must be at least so big for it. In coarse steps, so that the windows need not grow and shrink all the time.
    pub fn room(&self) -> Option<Room> {
        if self.cloud + self.pool == 0.0 && !self.rings() && self.prints.is_empty() {
            return None;
        }
        let shore = if self.pool > 0.0 { POOL * 1.12 + 0.1 } else { 0.0 };
        let far = |s: f32| self.prints.iter().map(|p| p.at.x * s + 0.45).fold((self.pool_at.x * s + shore).max(1.75), f32::max);
        let coarse = |x: f32| if x > 1.75 { (x * 2.0).ceil() * 0.5 } else { x };
        Some(Room { left: coarse(far(-1.0)), right: coarse(far(1.0)), up: if self.cloud > 0.0 { 3.6 } else { 0.6 }, down: 0.6 })
    }

    // ---- pictures ----

    /// What lies on the ground and what falls behind the duck: only where `body` leaves room for it.
    pub fn floor(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        self.feet(c, body, cam);
        if self.pool > 0.0 {
            self.water(c, body, cam);
        }
        for o in self.drops.iter().filter(|o| !o.near) {
            self.drop(c, Some(body), cam, o);
        }
    }
    /// What is in front of it: drops on their way to the puddle, and the cloud. But whoever is lifted out of the rain comes up
    /// through that while it clears up: then it is behind `body`, or it would lie over its face.
    pub fn air(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        for o in self.drops.iter().filter(|o| o.near) {
            self.drop(c, None, cam, o);
        }
        if self.cloud > 0.0 {
            self.cloud(c, self.clears.then_some(body), cam);
        }
    }

    /// The prints. Where two of them overlap it is as wet as the wetter one, not darker: it is all one water.
    fn feet(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let all: Vec<_> = self.prints.iter().map(|p| (p, p.cast(cam), pixel(cam, p.at).floor())).collect();
        for (i, (p, cast, at)) in all.iter().enumerate() {
            let high = cast.cover.len() / cast.wide;
            let half = Vec2::new(cast.wide as f32, high as f32) * 0.5;
            let mid = *at + Vec2::new(cast.from[0] as f32, cast.from[1] as f32) + half;
            let older: Vec<_> = all[..i].iter().filter(|o| o.2.distance(*at) < 2.5 * LONG * cam.unit).collect();
            fill(c, mid, half, |q| {
                let q = q + mid;
                let a = p.wet_at(cast, q - *at);
                if a <= 0.0 {
                    return (0, 0.0);
                }
                let was = older.iter().map(|(p, cast, at)| p.wet_at(cast, q - *at)).fold(0.0, f32::max);
                (WET, (a - was).max(0.0) / (1.0 - was) * free(body, q))
            });
        }
    }

    fn water(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let u = cam.unit;
        let k = self.pool.sqrt();
        let r = Vec2::new(POOL, POOL * FLAT) * k * u;
        let mid = pixel(cam, self.pool_at);
        let rings: Vec<(Vec2, f32, f32)> = self.rings.iter().map(|o| {
            let t = o.t / RING;
            (pixel(cam, o.at) - mid, (0.02 + 0.26 * o.size * (1.0 - (1.0 - t).powi(2))) * u, (1.0 - t).powf(1.4))
        }).collect();
        let shore = cam.y + 0.03 * u;
        let (thin, drift) = (0.016 * u, self.t * 0.7);
        fill(c, mid, r * 1.12, |p| {
            // Not quite round.
            let n = p / r;
            let n = Vec2::new(n.x, n.y + 0.10 * (n.x * 2.6 + 0.9).sin()) * (1.0 + 0.045 * (n.x * 4.1 - 1.0).sin());
            let l = n.length().max(1e-3);
            let inside = (1.0 - l) * l / (n / r).length().max(1e-6);
            let a = (inside + 0.5).clamp(0.0, 1.0);
            if a <= 0.0 {
                return (0, 0.0);
            }
            // The rings: a bright crest with a dark one before and after it.
            let (mut wave, mut push) = (0.0, 0.0);
            for &(o, r, s) in &rings {
                let q = Vec2::new(p.x - o.x, (p.y - o.y) / FLAT);
                let e = (q.length() - r) / (thin * 2.2);
                if e.abs() < 3.0 {
                    let w = (1.0 - 1.4 * e * e) * (-0.7 * e * e).exp() * s;
                    wave += w;
                    push += w * q.x.signum();
                }
            }
            let q = p + mid;
            // It is thicker at the near edge, and the light catches it there.
            let near = smooth(-0.5, 0.9, n.y);
            let edge = smooth(2.6 * thin, 0.0, inside);
            let mut rgb = [0x93 as f32, 0xBE as f32, 0xDE as f32];
            let mut cover = 0.44 + 0.10 * near;
            blend(&mut rgb, &mut cover, [0x5C as f32, 0x8D as f32, 0xB4 as f32], edge * (0.30 + 0.35 * near));
            // Whoever bends over it sees itself, upside down and not quite still.
            let from = Vec2::new(q.x + (push * 2.2 + (q.y * 0.30 + drift).sin() * 0.5) * u * 0.01, shore - (q.y - shore) * 2.5);
            let own = at(body, from);
            let mirror = own[3] / 255.0;
            if mirror > 0.0 {
                let own = [own[0] / mirror, own[1] / mirror, own[2] / mirror];
                blend(&mut rgb, &mut cover, own, mirror * 0.42 * (1.0 - 0.6 * near) * smooth(0.0, 3.0 * thin, inside));
            }
            let shine = edge * smooth(3.0 * thin, 1.2 * thin, inside) * smooth(0.6 * thin, 1.4 * thin, inside) * (0.25 + 0.55 * near);
            blend(&mut rgb, &mut cover, [255.0; 3], (shine + wave.max(0.0) * 0.62).min(0.85));
            blend(&mut rgb, &mut cover, [0x4E as f32, 0x7F as f32, 0xA8 as f32], (-wave).max(0.0) * 0.9);
            (pack(rgb), cover * a * smooth(0.0, 0.25, self.pool) * free(body, q))
        });
    }

    fn drop(&self, c: &mut Canvas, body: Option<&Canvas>, cam: &Cam, o: &Drop) {
        let u = cam.unit;
        let mid = pixel(cam, o.at);
        let (r, long) = (0.0145 * u, 0.090 * u);
        let a = smooth(0.0, 0.10, self.over.y - 0.10 - o.at.y) * if o.near { 0.85 } else { 0.55 };
        fill(c, mid - Vec2::new(0.0, long * 0.5), Vec2::new(r + 1.0, long * 0.5 + r + 1.0), |p| {
            let p = p + Vec2::new(0.0, -long * 0.5);
            let h = (-p.y / long).clamp(0.0, 1.0);
            let d = Vec2::new(p.x, p.y + h * long).length() - r * (1.0 - 0.75 * h);
            let hide = body.map_or(1.0, |b| free(b, p + mid));
            (0x6BA3D6, (0.5 - d).clamp(0.0, 1.0) * a * hide)
        });
    }

    /// Puffs that melt into one another, lit like the duck: from above, a little from the left.
    fn cloud(&self, c: &mut Canvas, body: Option<&Canvas>, cam: &Cam) {
        let grow = self.wide();
        let u = cam.unit * grow;
        let mid = pixel(cam, self.over + Vec2::new(0.0, 0.018 * (self.t * 0.9).sin()));
        let heavy = smooth(0.25, 1.0, self.cloud);
        let there = smooth(0.0, 0.30, self.cloud);
        let puffs: [(Vec2, f32); PUFFS.len()] = std::array::from_fn(|i| {
            let (p, r) = PUFFS[i];
            // While it forms or clears up its puffs are small and loose.
            let own = smooth(0.12 * i as f32, 0.55 + 0.09 * i as f32, there * 1.05);
            let r = r * lerp(0.35, 1.0, own) * (1.0 + 0.030 * (self.t * 0.8 + i as f32 * 2.1).sin());
            (Vec2::new(p.x, -p.y) * u * lerp(1.18, 1.0, own), r * 1.42 * u)
        });
        let tone = |light: u32, dark: u32| {
            let (a, b) = (rgb(light), rgb(dark));
            [0, 1, 2].map(|i| lerp(a[i], b[i], heavy))
        };
        let (light, shade) = (tone(0xFBFDFF, 0xCBD5E1), tone(0xBFCEDF, 0x75849C));
        fill(c, mid, Vec2::new(0.62, 0.46) * u * 1.08, |p| {
            let (mut f, mut g) = (0.0, Vec2::ZERO);
            for &(o, r) in &puffs {
                let q = p - o;
                let k = 1.0 - q.length_squared() / (r * r);
                if k > 0.0 {
                    f += k * k * k;
                    g += q * (6.0 * k * k / (r * r));
                }
            }
            // Flat below, as if it lay on something.
            let low = (p.y / u - 0.13) * 5.0;
            if low > 0.0 {
                f -= low * low;
                g.y += 10.0 * low / u;
            }
            const EDGE: f32 = 0.16;
            let a = ((f - EDGE) / g.length().max(1e-5) + 0.5).clamp(0.0, 1.0);
            if a <= 0.0 {
                return (0, 0.0);
            }
            let n = (g * u * 0.42).extend(0.55 + 0.75 * f.min(1.6)).normalize();
            let l = smooth(-0.55, 0.95, n.x * -0.34 + n.y * -0.80 + n.z * 0.50);
            // A bit of light comes through its thin edge.
            let l = (l + 0.10 * smooth(0.5, 0.15, f)).min(1.0);
            let col = [0, 1, 2].map(|i| lerp(shade[i], light[i], l));
            (pack(col), a * there * 0.96 * body.map_or(1.0, |b| free(b, p + mid)))
        });
    }
}

/// The soft shade under something that lies on the ground from `base.x` to `base.y`, so `dark`; not where `body` is.
pub fn shade(c: &mut Canvas, body: &Canvas, cam: &Cam, base: Vec2, dark: f32) {
    let r = Vec2::new((base.y - base.x) * 0.5 + 0.16, 0.150) * cam.unit;
    let mid = pixel(cam, Vec2::new((base.x + base.y) * 0.5, -0.005));
    fill(c, mid, r * 1.25, |p| {
        let d = (p / r).length_squared();
        (0x3A2A1E, if d > 1.56 { 0.0 } else { ((-d * 2.0).exp() - 0.044) * dark * free(body, p + mid) })
    });
}

impl Print {
    /// How it covers the pixels, for this camera.
    fn cast(&self, cam: &Cam) -> Ref<'_, Cast> {
        let at = pixel(cam, self.at);
        let off = at - at.floor();
        let key = off.extend(cam.unit);
        if (self.cast.borrow().key - key).abs().max_element() > 0.05 {
            let long = LONG * cam.unit;
            let (sin, cos) = self.yaw.sin_cos();
            // From the ground in front of its heel (x to one side, y ahead; the foot is 1 long) to pixels, and back.
            let there = |p: Vec2| Vec2::new(p.x * cos + (p.y - BALL) * sin, ((p.y - BALL) * cos - p.x * sin) * DEEP) * long;
            let back = |q: Vec2| {
                let g = Vec2::new(q.x, q.y / DEEP) / long;
                Vec2::new(g.x * cos - g.y * sin, g.x * sin + g.y * cos + BALL)
            };
            // Its edge is soft: so many pixels wide.
            let soft = 1.4 * (cam.unit / 100.0).max(1.0);
            let round = Vec2::new(1.0, DEEP) * (ROUND * long) + soft;
            let ends = [Vec2::ZERO, tip(0.0), tip(APART), tip(-APART)].map(there);
            let (lo, hi) = ends.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p - round), b.max(*p + round)));
            let (lo, hi) = ((lo + off).floor(), (hi + off).ceil());
            let size = hi - lo;
            let cover = (0..size.y as usize).flat_map(|y| (0..size.x as usize).map(move |x| Vec2::new(x as f32 + 0.5, y as f32 + 0.5) + lo - off)).map(|q| {
                // The ground is seen from the side: a step up the picture goes further on it than one to the side.
                let [d, right, down] = [q, q + Vec2::X * 0.5, q + Vec2::Y * 0.5].map(|q| webbed(back(q)));
                [0, 1].map(|i| {
                    let each = 2.0 * Vec2::new(right[i] - d[i], down[i] - d[i]).length();
                    (255.0 * (0.5 - d[i] / (each * soft).max(1e-5)).clamp(0.0, 1.0)) as u8
                })
            }).collect();
            *self.cast.borrow_mut() = Cast { key, from: [lo.x as i32, lo.y as i32], wide: size.x as usize, cover };
        }
        self.cast.borrow()
    }
    /// How wet a pixel is, `q` from the one it lies in. The web dries first.
    fn wet_at(&self, cast: &Cast, q: Vec2) -> f32 {
        let (x, y) = (q.x.floor() as i32 - cast.from[0], q.y.floor() as i32 - cast.from[1]);
        if x < 0 || y < 0 || x as usize >= cast.wide {
            return 0.0;
        }
        let Some(&[toes, web]) = cast.cover.get(y as usize * cast.wide + x as usize) else { return 0.0 };
        let left = smooth(DRY * self.wet, DRY * self.wet * 0.25, self.t);
        (TOES * toes as f32).max(WEB * left * web as f32) / 255.0 * self.wet * left * smooth(0.0, 0.10, self.t)
    }
}

/// The foot of a print, 1 long: how round its toes are at their ends, and its heel; the angle from one toe to the next.
const ROUND: f32 = 0.17;
const HEEL: f32 = 0.115;
const APART: f32 = 0.62;
/// Where the round end of a toe is that points so far to the side: those on both sides are a little shorter.
fn tip(turn: f32) -> Vec2 {
    let (sin, cos) = turn.sin_cos();
    Vec2::new(sin, cos) * (if turn == 0.0 { 1.0 } else { 0.95 } - ROUND)
}
/// How far a place on the ground lies outside of its three toes, and outside of the web between them, which ends in two shallow
/// bows. (From its heel: x to one side, y ahead.)
fn webbed(p: Vec2) -> [f32; 2] {
    let p = Vec2::new(p.x.abs(), p.y);
    let one = |turn: f32| {
        let long = tip(turn).length();
        toe(Vec2::from_angle(turn).rotate(p) - Vec2::Y * long, ROUND, HEEL, long)
    };
    let (far, way) = (p.length(), p.x.atan2(p.y));
    let bow = 0.80 + 0.15 * (2.0 * way / APART - 1.0).powi(2);
    [melt(one(0.0), one(APART), 0.07), (far - bow).max(far * (way - APART).clamp(-1.0, 1.0))]
}

/// Pixels of a place on the stage. Everything here is flat: nothing gets nearer or further.
fn pixel(cam: &Cam, p: Vec2) -> Vec2 {
    Vec2::new(cam.x + p.x * cam.unit, cam.y - p.y * cam.unit)
}
/// How much of a pixel the duck leaves free, 0 to 1.
fn free(body: &Canvas, p: Vec2) -> f32 {
    1.0 - at(body, p)[3] / 255.0
}
fn at(c: &Canvas, p: Vec2) -> [f32; 4] {
    if p.x < 0.0 || p.y < 0.0 || p.x >= c.w as f32 || p.y >= c.h as f32 {
        return [0.0; 4];
    }
    c.px[p.y as usize * c.w + p.x as usize].map(f32::from)
}
fn rgb(x: u32) -> [f32; 3] {
    [(x >> 16 & 255) as f32, (x >> 8 & 255) as f32, (x & 255) as f32]
}
fn pack(c: [f32; 3]) -> u32 {
    let [r, g, b] = c.map(|v| v.clamp(0.0, 255.0) as u32);
    r << 16 | g << 8 | b
}
/// Lays a colour over what a pixel has so far.
fn blend(rgb: &mut [f32; 3], cover: &mut f32, over: [f32; 3], a: f32) {
    let sum = a + *cover * (1.0 - a);
    if sum > 1e-4 {
        for i in 0..3 {
            rgb[i] = (over[i] * a + rgb[i] * *cover * (1.0 - a)) / sum;
        }
        *cover = sum;
    }
}
/// Like `Canvas::wash`, for flat things; it fades out towards the edge of the picture instead of being cut off there.
fn fill(c: &mut Canvas, mid: Vec2, half: Vec2, f: impl Fn(Vec2) -> (u32, f32)) {
    const SOFT: f32 = 8.0;
    let (a, b) = ((mid - half).floor().max(Vec2::ONE), (mid + half).ceil().min(Vec2::new(c.w as f32, c.h as f32) - 1.0));
    if a.x >= b.x || a.y >= b.y {
        return;
    }
    for y in a.y as usize..b.y as usize {
        for x in a.x as usize..b.x as usize {
            let (rgb, k) = f(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid);
            if k > 0.002 {
                let edge = x.min(c.w - 1 - x).min(y).min(c.h - 1 - y) as f32;
                c.blend(x, y, rgb, k * (edge / SOFT).min(1.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::by_name;
    use crate::pet::{Area, Pet};
    use crate::util::Now;

    /// So big are the small, the middle and the large duck, and the middle one on a screen twice as fine.
    const UNITS: [f32; 4] = [74.0, 100.0, 134.0, 200.0];

    /// What wet feet have left on the glass a second ago: with nobody around, and everything twice as wide as a print.
    fn after(unit: f32, feet: &[(Vec2, f32)]) -> Canvas {
        let mut sky = Weather::default();
        for &(at, yaw) in feet {
            sky.print(at, yaw, 1.0);
        }
        sky.step(1.0, Vec2::ZERO, unit, &mut Rng::new(1));
        let side = (0.9 * unit) as usize;
        let mut c = Canvas::new(side, side);
        let mid = side as f32 * 0.5;
        sky.floor(&mut c, &Canvas::new(side, side), &Cam::new(mid, mid, unit, 0.1));
        c
    }
    fn most(c: &Canvas) -> f32 {
        c.px.iter().map(|p| p[3]).max().unwrap() as f32
    }

    #[test]
    fn a_print_has_three_toes_and_a_web_between_them() {
        for unit in UNITS {
            // It goes to the right, to the left, and comes to us; and one foot points a little further out than the other.
            for yaw in [1.39, 1.75, -1.39, -1.75, 0.0] {
                let c = after(unit, &[(Vec2::ZERO, yaw)]);
                let most = most(&c);
                let on = |a: usize, b: usize| (if yaw == 0.0 { c.px[a * c.w + b] } else { c.px[b * c.w + a] })[3] as f32 / most;
                // Across its way: where the toes press, and how wet it is between two of them.
                let toes = (0..c.w).filter(|&a| {
                    let runs = (1..c.w).filter(|&b| on(a, b) > 0.8 && on(a, b - 1) <= 0.8).count();
                    let (first, last) = ((0..c.w).find(|&b| on(a, b) > 0.8), (0..c.w).rfind(|&b| on(a, b) > 0.8));
                    runs == 3 && (first.unwrap()..last.unwrap()).all(|b| on(a, b) > 0.4)
                });
                let n = toes.count();
                assert!(n as f32 > 0.02 * unit, "{unit}, turned by {yaw}: three toes with a web between them only in {n} rows");
            }
        }
    }

    #[test]
    fn a_print_is_soft_and_shows_no_bright_rim_in_the_dark() {
        for unit in UNITS {
            for yaw in [1.39, 1.75, -1.39, -1.75, 0.0] {
                let c = after(unit, &[(Vec2::ZERO, yaw)]);
                let most = most(&c);
                let on = |x: usize, y: usize| c.px[y * c.w + x][3] as f32 / most;
                let steps = (1..c.h).flat_map(|y| (1..c.w).map(move |x| (x, y))).map(|(x, y)| (on(x, y) - on(x - 1, y)).abs().max((on(x, y) - on(x, y - 1)).abs()));
                let step = steps.fold(0.0, f32::max);
                assert!(step < 0.85, "{unit}, turned by {yaw}: it ends at once, {step} from one pixel to the next");
                // On a nearly black desktop, as bright as it gets anywhere, and where it is wettest.
                let lit = |p: &[u8; 4]| p[..3].iter().map(|&v| v as f32).sum::<f32>() / 3.0 + 33.0 * (1.0 - p[3] as f32 / 255.0);
                let (rim, toe) = (c.px.iter().map(lit).fold(0.0, f32::max), c.px.iter().max_by_key(|p| p[3]).map(lit).unwrap());
                assert!(rim < toe + 3.0, "{unit}, turned by {yaw}: {rim} at its rim, {toe} on a toe");
            }
        }
    }

    #[test]
    fn where_two_prints_meet_it_is_no_darker() {
        for unit in UNITS {
            let (one, two) = (most(&after(unit, &[(Vec2::ZERO, 1.39)])), most(&after(unit, &[(Vec2::ZERO, 1.39), (Vec2::new(0.09, -0.09), 1.75)])));
            assert!(two < one * 1.02, "{unit}: {two} instead of {one}");
        }
    }

    #[test]
    fn coming_home_it_leaves_one_print_after_the_other() {
        let now = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut p = Pet::new(7, now);
        (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }], Vec2::new(960.0, 700.0));
        p.home = p.spot;
        p.play(by_name("back", "").unwrap(), 0.0);
        for _ in 0..1110 {
            p.tick(1.0 / 60.0, now);
        }
        let unit = p.unit();
        let air = p.frame().air;
        // Whatever is blue on the desktop, seen from the side: nowhere do they lie in pairs, with a bare stretch before the next.
        let wet = |p: &[u8; 4]| p[3] > 12 && p[2] as i32 > p[0] as i32 + 6;
        let all: Vec<usize> = (0..air.w).filter(|x| (0..air.h).any(|y| wet(&air.px[y * air.w + x]))).collect();
        let bare = all.windows(2).map(|w| w[1] - w[0] - 1).max().unwrap() as f32 / unit;
        let long = (all[all.len() - 1] - all[0]) as f32 / unit;
        assert!(long > 1.5 && bare < 0.1, "on {long} of its way there is nothing for {bare}");
    }
}
