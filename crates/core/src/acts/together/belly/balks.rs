//! Nobody draws on this belly: ways to let people wait that only this deed has. All of them are about hiding it, and none of them works.
use super::face::EYES;
use super::play::{over_it, round, BENDS, MIDDLE};
use crate::acts::keys::{osc, wings};
use crate::acts::together::ink::{laid, Ink, Pen, Spot, CRAYON};
use crate::acts::together::{find, says};
use crate::acts::{Act, Ctx, Flow, Reach};
use crate::fx::Bit;
use crate::mien;
use crate::pose::Wing;
use crate::props::crayon;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::TAU;

/// Its own no, in its own words.
fn tells(c: &mut Ctx, occasion: &str) {
    if let Some(k) = find("belly") {
        says(c, k, occasion, 0);
        c.sound(Sound::Ga, 0.94, 0.55);
    }
}
/// It has heard them: that is seen first of all.
fn hears(c: &mut Ctx) {
    let k = hold(c.t, 0.30, 0.05, 0.16);
    c.pose.squash += 0.05 * k;
    c.pose.tuft.y -= 0.30 * k;
}
/// It gives in.
fn yields(c: &mut Ctx, at: f32) {
    let t = c.t - at;
    c.pose.squash += 0.06 * hold(t - 0.12, 0.36, 0.10, 0.20) - 0.07 * hold(t, 0.16, 0.06, 0.10);
}

/// It covers its belly with both wings: nothing to be seen. They get as far as its sides. Then it looks down there.
#[derive(Default)]
pub struct Covers {
    on: f32,
    full: f32,
}
impl Act for Covers {
    fn name(&self) -> &'static str {
        "belly.covers"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        hears(c);
        self.on = smooth(0.06, 0.20, t) * smooth(2.02, 1.85, t);
        self.full = round(&c.was);
        let p = &mut *c.pose;
        // (It bends over it, for that is how far they get.)
        let bends = smooth(0.05, 0.25, t) * smooth(2.25, 1.90, t);
        p.lean.x = BENDS * bends;
        mien::HUFFY.strong(0.9).looking(0.0, 0.10).on(p, smooth(0.0, 0.15, t));
        wings(p, 0.75 * self.on, 1.1 * self.on);
        p.head.x = -0.26 * bends + 0.10 * hold(t - 0.1, 1.1, 0.15, 0.1);
        p.tail.x = 0.6 * osc(t, 4.0) * hold(t - 0.45, 0.75, 0.1, 0.2);
        // There is a lot of it in the middle. It looks at that for a while.
        let down = smooth(1.16, 1.30, t) * smooth(2.25, 2.10, t);
        mien::STARTLED.strong(0.7).looking(0.0, -1.0).on(p, down);
        p.beak = 0.0;
        p.head.x = lerp(p.head.x, -0.34, down);
        p.squash -= 0.055 * smooth(1.72, 1.86, t) * smooth(2.30, 2.15, t);
        if c.at(0.08) {
            tells(c, "covers");
        }
        if c.at(0.18) {
            c.sound(Sound::Flap, 1.3, 0.35);
            c.soft.kick(Node::Belly, vec3(0.0, 0.0, -1.2));
        }
        if c.at(1.82) {
            c.sound(Sound::Sigh, 1.2, 0.5);
        }
        if t > 2.3 { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        [1.0, -1.0].map(|m| over_it(m, MIDDLE, 1.0, self.full, self.on))
    }
}

/// Today it only has a back, and shows that from its best side. One glance over its shoulder: they have a crayon. Then it turns on, the
/// whole way round, and there is the front again, fresh from the wash.
#[derive(Default)]
pub struct Back;
impl Act for Back {
    fn name(&self) -> &'static str {
        "belly.back"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let you = c.hand.pointer.map_or(1.0, |p| if p.x < c.spot.x { -1.0 } else { 1.0 });
        hears(c);
        let round = smooth(1.62, 1.98, t);
        let p = &mut *c.pose;
        let yaw = you * (lerp(0.0, PI_BACK, back_out(part(0.04, 0.36, t))) + (TAU - PI_BACK) * round);
        p.yaw = if yaw.abs() > 0.5 * TAU { yaw - you * TAU } else { yaw };
        mien::SMUG.looking(0.6 * you, 0.1).on(p, 1.0);
        let shows = hold(t - 0.40, 0.72, 0.12, 0.10);
        p.hips.x = 0.055 * osc(t - 0.40, 2.8) * shows;
        p.tail = vec2(0.95 * osc(t - 0.40, 2.8), 0.5) * shows;
        wings(p, 0.55 * shows, -0.2 * shows);
        let peeps = hold(t - 1.10, 0.55, 0.12, 0.10);
        p.head += vec3(0.0, -1.0 * you * peeps, 0.06 * you * peeps);
        mien::KEEN.looking(-0.9 * you, 0.0).on(p, peeps);
        // Here it is.
        let there = smooth(1.75, 1.95, t);
        mien::SMILE.on(p, there);
        p.at.y += 0.10 * bump(round);
        p.squash += 0.06 * bump(round);
        wings(p, 0.9 * bump(part(1.65, 2.2, t)), 0.0);
        if c.at(0.14) {
            tells(c, "back");
        }
        if c.at(1.62) {
            c.sound(Sound::Flap, 1.2, 0.5);
        }
        if t > 2.3 { Flow::Done } else { Flow::Stay }
    }
}
/// So far it turns to show its back (radians).
const PI_BACK: f32 = 2.85;

/// It has a crayon already. One dot, and that is that: the picture is finished. And there is no crayon here; what sticks out behind its
/// head is something else.
#[derive(Default)]
pub struct Dot {
    /// How much of the crayon is there; 0 it is in its wing, 1 behind its back; how far its tip is from the place where the dot goes.
    size: f32,
    away: f32,
    up: f32,
    off: f32,
    /// How large the dot is; how much of its colour is there.
    dot: f32,
    fresh: f32,
    ink: OnceCell<(Ink, crate::rig::Dot)>,
}
impl Act for Dot {
    fn name(&self) -> &'static str {
        "belly.dot"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        hears(c);
        self.size = back_out(part(0.04, 0.20, t));
        self.away = smooth(0.62, 0.82, t);
        // Up it comes behind its back, further and further, and down again as soon as it is seen.
        self.up = smooth(0.82, 1.50, t) * smooth(2.12, 1.92, t);
        self.off = smooth(TOUCHES, 0.22, t) + smooth(TOUCHES + 0.12, TOUCHES + 0.22, t);
        self.dot = back_out(part(TOUCHES, TOUCHES + 0.10, t));
        self.fresh = smooth(2.30, 2.05, t);
        let p = &mut *c.pose;
        let out = hold(t, 0.70, 0.10, 0.12);
        mien::KEEN.looking(0.1, -1.0).on(p, out);
        p.wing[0] = Wing { raise: 0.95 * out + 0.55 * self.away * smooth(2.2, 1.9, t), swing: 1.25 * out - 1.15 * self.away * smooth(2.2, 1.9, t), twist: 0.0 };
        p.head.x = -0.28 * out;
        p.squash -= 0.04 * hold(t - 0.40, 0.20, 0.03, 0.12);
        let done = smooth(0.70, 0.86, t);
        mien::SMUG.looking(0.0, 0.10).on(p, done);
        p.head = p.head.lerp(vec3(0.14, -0.10, 0.06), done);
        p.tail.x = 0.6 * osc(t, 4.0) * hold(t - 0.85, 0.65, 0.1, 0.15);
        // What are they looking at?
        let sees = smooth(1.52, 1.64, t) * smooth(2.25, 2.05, t);
        mien::KEEN.looking(1.0, 0.8).on(p, sees);
        p.head = p.head.lerp(vec3(0.10, 0.42, 0.0), sees);
        if c.at(TOUCHES) {
            c.sound(Sound::Pop, 1.55, 0.5);
            c.soft.kick(Node::Belly, vec3(0.0, 0.0, -1.4));
            c.fx.pop(Bit::Star, PLACE + vec2(0.16, 0.14), c.rng);
        }
        if c.at(0.80) {
            tells(c, "dot");
        }
        if c.at(1.92) {
            c.sound(Sound::SquishIn, 1.2, 0.4);
        }
        yields(c, 1.90);
        if t > 2.3 { Flow::Done } else { Flow::Stay }
    }
    /// Somebody does not want to wait: the dot fades and the crayon shrinks, and neither of them is gone in one picture.
    fn pack(&mut self, dt: f32) -> bool {
        (self.fresh, self.size) = ((self.fresh - dt / 0.15).max(0.0), (self.size - dt / 0.15).max(0.0));
        self.fresh + self.size > 0.0
    }
    fn reach(&self) -> [Reach; 2] {
        // It is just long enough for that, with a crayon.
        let grip = smooth(0.0, 0.8, self.size) * (1.0 - self.away);
        let to = PLACE.extend(0.66) + HOLDS * 0.30 + (HOLDS * 0.16 + Vec3::Y * 0.05) * self.off;
        [Reach { to, along: vec3(-0.8, -0.1, 0.3), out: vec3(0.3, 0.5, 0.8), round: 0.0, grip }, Reach::default()]
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let cam = &cam.worn();
        let (ink, there) = self.ink.get_or_init(|| {
            let ring: Vec<Vec2> = (0..=10).map(|i| PLACE - vec2(0.0, 0.44) + Vec2::from_angle(i as f32 / 10.0 * TAU) * 0.024).collect();
            let ring = laid(rig, &Spot::BELLY, &ring);
            let first = ring[0];
            (Ink::of(vec![ring]), first)
        });
        ink.show(rig, cam, &Pen { wide: 1.1 * CRAYON.wide * self.dot, fresh: if self.dot > 0.0 { self.fresh } else { 0.0 }, ..CRAYON }, &|_, _| Vec2::ZERO);
        if self.size > 0.0 {
            // Its tip goes to the skin there, wherever that is just now; its wing holds the other end.
            let wing = Vec3::from(rig.hook(Hook::WingL).translation);
            let tip = rig.stands(there, cam).0 + HOLDS * (0.02 + 0.22 * self.off);
            let here = (tip, (wing + vec3(0.0, 0.03, 0.06) - tip).normalize_or(HOLDS));
            // Behind it one sees only the end of it, beside its head.
            let there = (vec3(0.60, 0.62 + 0.62 * self.up, -0.38), vec3(0.62, 1.0, 0.0));
            let at = crayon::At { tip: here.0.lerp(there.0, self.away), up: here.1.lerp(there.1, self.away), size: self.size, left: 1.0 };
            crayon::draw(rig, &at, [CRAYON.colour; 2], cam);
        }
    }
}
/// When the crayon touches its belly (seconds), where that is (on the duck at rest: that eye which is on the side of its wing), and which
/// way the crayon goes from there to its wing.
const TOUCHES: f32 = 0.44;
const PLACE: Vec2 = EYES[1];
const HOLDS: Vec3 = vec3(0.68, 0.24, 0.69);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::by_name;
    use crate::look::SHOULDER;
    use crate::mood::Care;
    use crate::pet::Pet;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::{Part, TILT};
    use crate::soft::Soft;
    use crate::touch::Pointer;
    use crate::util::Now;

    /// Its wings go over its belly from both edges of its body, where its shoulders are, and what is missing is in the middle: no strip of
    /// bare belly is left outside of them, or they would lie there like two petals.
    #[test]
    fn its_wings_come_from_its_sides() {
        const W: usize = 420;
        const H: usize = 380;
        let (unit, low) = (120.0, 350.0);
        let cam = Cam::new(210.0, low, unit, TILT);
        let (mut rig, mut r) = (Rig::new(), Raster::new(W, H));
        for (g, full) in [(1.0, 0.0), (1.35, 0.0), (1.35, 0.5)] {
            let mut picture = |over: bool| {
                let p = Pose { life: 0.0, size: g, belly: full, squash: 0.95, lean: vec3(BENDS, 0.0, 0.0), head: vec3(-0.30, 0.0, 0.0), wing: [Wing { raise: 2.5, swing: 0.0, twist: 0.0 }; 2], ..Pose::default() };
                rig.reach = [1.0, -1.0].map(|m| over_it(m, MIDDLE, g, full, f32::from(over)));
                rig.bend(&p, &Soft::default(), &cam);
                let mut px = vec![[0u8; 4]; W * H];
                rig.draw(&mut r, &mut px, &p, true, unit * g);
                px
            };
            let (with, bare) = (picture(true), picture(false));
            let (mut rows, mut near) = (0, f32::MAX);
            for y in (low - 0.70 * unit * g) as usize..(low - 0.56 * unit * g) as usize {
                let row = |px: &[[u8; 4]]| px[y * W..(y + 1) * W].to_vec();
                let (with, bare) = (row(&with), row(&bare));
                let other: Vec<usize> = (210..W).filter(|&x| (0..4).any(|c| with[x][c].abs_diff(bare[x][c]) > 14)).collect();
                let edge = (210..W).rev().find(|&x| bare[x][3] > 128).unwrap_or(210);
                if let (Some(first), Some(last)) = (other.first(), other.last()) {
                    near = near.min((first - 210) as f32 / (unit * g));
                    rows += u32::from(last + 4 >= edge);
                }
            }
            assert!(rows as f32 > 0.5 * 0.14 * unit * g, "{g}, {full}: only {rows} rows of its wing begin at its side");
            assert!((0.20..0.46).contains(&near), "{g}, {full}: its wing ends {near} from the middle");
        }
    }

    /// And there is a line all around them, wherever its mouth has got to. A wing that has to stop short, for the mouth is out on its side,
    /// must not come at us: there it shows the edge of its own fold, and that has none.
    #[test]
    fn its_wings_have_a_line_all_around() {
        const W: usize = 420;
        const SMILE: [Vec2; 4] = [vec2(-0.21, 0.35), vec2(-0.08, 0.25), vec2(0.07, 0.25), vec2(0.21, 0.35)];
        let (wings, skin) = ([Part::WingL as u8, Part::WingR as u8], Part::Skin as u8);
        let (mut rig, mut r) = (Rig::new(), Raster::new(W, W));
        for (meals, most) in [(0, 0.08), (6, 0.25)] {
            let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
            let mut p = Pet::new(1, now);
            p.memory.born = 1.7e9;
            p.begin();
            for _ in 0..meals {
                p.mood.care(Care::Food(false), now.later(-20.0));
            }
            p.play(by_name("do", "belly,hush").unwrap(), 0.0);
            let (mut down, mut n, mut torn) = (false, 0, Vec::new());
            for f in 0..34 * 60 {
                let t = f as f32 / 60.0;
                // A hand draws a mouth.
                let k = (t - 3.4) * 1.25;
                if (0.0..1.05).contains(&k) {
                    p.frame();
                    let far = k.min(0.999) * 3.0;
                    let at = SMILE[far as usize].lerp(SMILE[far as usize + 1], far.fract()) * p.pose().size + Vec2::X * p.pose().at.x;
                    let to = p.spot + vec2(at.x, -at.y) * p.unit();
                    p.pointer(if k >= 1.0 { Pointer::Up(to) } else if down { Pointer::Move(to) } else { Pointer::Down(to) });
                    down = true;
                }
                p.tick(1.0 / 60.0, now.later(t as f64));
                if f % 6 > 0 || p.rig.reach.iter().any(|r| r.grip < 1.0) {
                    continue;
                }
                let cam = Cam::new(210.0 - p.pose().at.x * 134.0, 380.0, 134.0, TILT);
                rig.reach = p.rig.reach;
                rig.bend(p.pose(), &p.soft, &cam);
                let mut px = vec![[255u8; 4]; W * W];
                rig.draw(&mut r, &mut px, p.pose(), true, cam.unit * p.pose().size);
                // (Its root grows out of the flesh, without a line.)
                let way = rig.hook_rest(Hook::WingL) - SHOULDER;
                let parts = rig.fronts(W, W, |m, at, _| {
                    let root = wings.contains(&m) && (vec3(at.x.abs(), at.y, at.z) - SHOULDER).dot(way) < 0.4 * way.length_squared();
                    [if root { 1.0 } else { (m as f32 + 1.0) * 10.0 / 255.0 }, 0.0, 0.0]
                });
                let part = |i: usize| parts[i][0];
                let dark = |i: usize| px[i][..3].iter().map(|c| *c as u32).sum::<u32>() < 500;
                for wing in wings {
                    let edge = (4 * W + 4..(W - 4) * W - 4).filter(|&i| part(i) == (wing + 1) * 10 && [i - 3, i + 3, i - 3 * W, i + 3 * W].iter().any(|&i| part(i) == (skin + 1) * 10));
                    let lined = edge.map(|i| (0..25).any(|k| dark(i + k % 5 + k / 5 * W - 2 - 2 * W))).collect::<Vec<_>>();
                    let share = lined.iter().filter(|l| **l).count() as f32 / lined.len().max(1) as f32;
                    n += 1;
                    if share < 0.93 {
                        torn.push(format!("{t:.1} s: {share:.2}"));
                    }
                }
            }
            assert!(n > 70 && torn.len() as f32 <= most * n as f32, "after {meals} meals: {} of {n}: {torn:?}", torn.len());
        }
    }
}
