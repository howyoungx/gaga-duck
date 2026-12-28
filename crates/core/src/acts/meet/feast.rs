//! Days that are not like the others: they have been together for so long, or it is a festival. One hello of such a day
//! says so, the first; and for two seconds something small happens, without a sound: the curl on its head bursts into
//! flower, or it throws a handful of paper.
use crate::acts::{year, Ctx};
use crate::lines::{self, Say};
use crate::look;
use crate::memory::Memory;
use crate::mesh::Mesh;
use crate::mood;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Rig};
use crate::shape::{ellipsoid, smax, sphere};
use crate::soft::Node;
use crate::util::{back_out, bump, part, smooth, Now};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::cell::OnceCell;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
enum Day {
    /// So many days together.
    Together(u32),
    Festival(Say),
}

pub struct Feast {
    day: Day,
    /// Seconds since it was spoken of; None: it has not come to that yet.
    t: Option<f32>,
}

/// So long it takes in all, and so long the flower shuts in the end.
const LEN: f32 = 1.95;
const SHUTS: f32 = 0.22;
/// The wings throw the paper up, and let go of it.
const TOSS: f32 = 0.55;
const GO: f32 = 0.14;
/// Its petals, from where they grow to their tips; how long they are.
const PETAL: [u32; 2] = [0xFF6F92, 0xFFB4C6];
const LONG: f32 = 0.20;

impl Feast {
    /// What today is, if it is anything, and nobody has been told yet. (Midnight, and a new year whose first page is still
    /// to come, are the calendar's: acts/year.rs.)
    pub fn today(now: Now, m: &Memory) -> Option<Self> {
        let turns = lines::festival(now) == Some(Say::Midnight) || year::late(now, m);
        if turns || m.greeted == mood::today(now) {
            return None;
        }
        let day = lines::days(m.born, now).map(Day::Together).or_else(|| lines::festival(now).map(Day::Festival));
        day.map(|day| Feast { day, t: None })
    }
    /// For looking at it: so many days ("30"), or a festival ("Spring").
    pub fn by_name(name: &str) -> Option<Self> {
        let festival = || lines::ALL.iter().find(|s| format!("{s:?}") == name).map(|&s| Day::Festival(s));
        let day = name.parse().ok().map(Day::Together).or_else(festival)?;
        Some(Feast { day, t: None })
    }

    /// Now it tells people, in words if they like to hear from it. That was it for today.
    pub fn begin(&mut self, c: &mut Ctx) {
        c.memory.greeted = mood::today(c.now);
        self.t = Some(0.0);
        if self.flower() {
            c.soft.kick(Node::Tuft, vec3(0.0, 2.5, 0.0));
        }
        if c.settings.talk {
            match self.day {
                Day::Together(n) => lines::tell_days(n, c.bubble, c.bags, c.rng),
                Day::Festival(s) => c.tell(s),
            }
        }
    }
    /// Goes on with it, on top of what the pose is already.
    pub fn step(&mut self, c: &mut Ctx) {
        let Some(t) = &mut self.t else { return };
        *t += c.dt;
        let t = *t;
        let Some(paper) = self.paper() else { return };
        let up = 1.5 * bump(part(0.0, TOSS, t));
        for w in &mut c.pose.wing {
            w.raise = w.raise.max(up);
        }
        if t >= GO && t - c.dt < GO {
            let tip = look::NODES[Node::WingL as usize].0;
            for s in [-1.0, 1.0] {
                // Not so far to the side that it leaves the picture.
                c.fx.paper(&paper, vec2(s * (tip.x + 0.12), look::NECK.y), 0.7 * s, c.rng);
            }
        }
    }
    /// Cut short: the flower shuts at once.
    pub fn shut(&mut self, dt: f32) {
        if let Some(t) = &mut self.t {
            *t = t.max(LEN - SHUTS) + dt;
        }
    }
    pub fn lively(&self) -> bool {
        self.t.is_some_and(|t| t < LEN)
    }
    /// How far it stands out above the curl: words hang higher then.
    pub fn tall(&self) -> f32 {
        (0.06 + LONG) * self.open(0)
    }

    fn flower(&self) -> bool {
        matches!(self.day, Day::Together(_) | Day::Festival(Say::SpringStarts))
    }
    /// The colours of the paper: when it is a festival, and when a year is full. Not yet on the last day of the year.
    fn paper(&self) -> Option<[u32; 7]> {
        const GOLD: u32 = 0xFFC63D;
        Some(match self.day {
            Day::Together(n) if n % 365 != 0 => return None,
            Day::Festival(Say::SpringStarts | Say::YearsEnd) => return None,
            Day::Festival(Say::Spring) => [0xF0483E, GOLD, 0xFF7A5C, 0xF0483E, GOLD, 0xF0483E, 0xFF9F38],
            Day::Festival(Say::DragonBoat) => [0x55B37A, 0xA9D46A, GOLD, 0x55B37A, 0x7ED08A, 0x5CC4F0, 0xA9D46A],
            Day::Festival(Say::MidAutumn) => [GOLD, 0xFFE08A, 0xFF9F38, GOLD, 0xFFE08A, 0xB59AF0, GOLD],
            _ => [0xFF7F9E, GOLD, 0x5CC4F0, 0x7ED08A, 0xFF9F38, 0xB59AF0, 0xFF7F9E],
        })
    }
    /// How far a part of the flower is open: first its heart (0), then the petals (1 to 5) one after the other.
    fn open(&self, i: usize) -> f32 {
        let Some(t) = self.t.filter(|_| self.flower()) else { return 0.0 };
        let late = 0.05 * i as f32;
        back_out(part(late, late + 0.32, t)) * (1.0 - smooth(LEN - SHUTS, LEN, t))
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        let sway = 0.10 * (self.t.unwrap_or(0.0) * 1.3 * TAU).sin();
        // It looks at us, and up a little.
        let on = rig.hook(Hook::Tuft) * Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.22) * Quat::from_rotation_z(sway), vec3(0.0, 0.06, 0.05));
        FLOWER.with(|k| {
            let [heart, petal] = k.get_or_init(grow);
            for i in 0..6 {
                let z = self.open(i);
                if z > 0.02 {
                    let turn = Quat::from_rotation_z(i as f32 * TAU / 5.0);
                    rig.add(if i == 0 { heart } else { petal }, &(on * Affine3A::from_scale_rotation_translation(Vec3::splat(z), turn, Vec3::ZERO)), Paint::SOFT, cam);
                }
            }
        });
    }
}

thread_local! {
    static FLOWER: OnceCell<[Mesh; 2]> = const { OnceCell::new() };
}

/// The heart of the flower, and a petal that points up: round, with a small notch at its tip, like a plum blossom's.
fn grow() -> [Mesh; 2] {
    let heart = |p: Vec3| ellipsoid(p, vec3(0.0, 0.0, 0.022), vec3(0.054, 0.054, 0.036));
    let petal = |p: Vec3| {
        // Its rim comes to the front a little.
        let q = vec3(p.x, p.y, p.z - 1.1 * p.y * p.y);
        smax(ellipsoid(q, vec3(0.0, 0.54 * LONG, 0.0), vec3(0.42 * LONG, 0.47 * LONG, 0.024)), -sphere(p, vec3(0.0, 1.08 * LONG, 0.04), 0.036), 0.02) * 0.8
    };
    let [low, high] = PETAL.map(hex);
    [
        Mesh::carve(&heart, vec3(0.0, 0.0, 0.022), vec3(1.0, 1.0, 0.7), 5, 0.05, &|_, _| hex(0xFFC63D)),
        Mesh::carve(&petal, vec3(0.0, 0.50 * LONG, 0.012), vec3(0.9, 1.0, 0.3), 7, 0.05, &|p, _| low.lerp(high, smooth(0.15 * LONG, 0.85 * LONG, p.y))),
    ]
}
