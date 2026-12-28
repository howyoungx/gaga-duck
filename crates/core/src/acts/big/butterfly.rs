//! A butterfly sits down on the tip of its beak. Now it must not move. Now it must not sneeze.
use super::{between, near, shifted, sized, way, Take};
use crate::acts::keys::{grin, k, osc, wings};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::face::Eye;
use crate::fx::Bit;
use crate::look;
use crate::props::toys;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{glide, hold, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3, Vec3A};
use std::cell::Cell;
use std::f32::consts::TAU;

/// It sits down, the beak begins to itch, the sneeze goes away, the duck is proud of itself, and then it comes.
const DOWN: f32 = 4.2;
const ITCH: f32 = 6.3;
const PHEW: f32 = 7.75;
const PROUD: f32 = 8.75;
const ACHOO: f32 = 9.5;
/// All of it is quiet, but for the end that is seldom (`Ctx::score`): a sneeze, which begins 0.31 s before it bursts out;
/// something has sat down on its head; hm? Hm? Well.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (ACHOO - 0.31, Sneeze, 1.4, 0.50), (ACHOO + 1.95, Ding, 1.6, 0.35), (ACHOO + 2.35, Hum, 1.35, 0.70), (ACHOO + 3.20, Hum, 1.5, 0.70), (ACHOO + 4.40, Sigh, 1.1, 0.65),
];

pub struct Butterfly {
    /// After the sneeze it sits on the duck's head for a while.
    hat: bool,
    take: Take,
    t: f32,
    /// Where it is in the air, and how it is turned.
    air: Vec3,
    bank: f32,
    /// How far its wings are folded, and where in the beat they are.
    flap: f32,
    beat: f32,
    /// The duck's eyes and head follow it.
    eyes: Vec2,
    head: Vec2,
    /// Where it was last seen: from there it flies off when somebody comes in between; and how far it has got, 0 to 1.
    seen: Cell<Affine3A>,
    off: f32,
}

impl Butterfly {
    pub fn new(hat: bool) -> Self {
        Butterfly {
            hat,
            take: Take::default(),
            t: 0.0,
            air: Vec3::ZERO,
            bank: 0.0,
            flap: 0.0,
            beat: 0.0,
            eyes: Vec2::ZERO,
            head: Vec2::ZERO,
            seen: Cell::new(Affine3A::IDENTITY),
            off: 0.0,
        }
    }
    /// When everything is over.
    fn end(&self) -> f32 {
        if self.hat { 18.9 } else { 15.1 }
    }
    /// On the beak, 0 to 1; on the head, 0 to 1.
    fn sits(&self) -> (f32, f32) {
        let t = self.t;
        let hat = if self.hat { smooth(ACHOO + 1.4, ACHOO + 1.95, t).min(smooth(ACHOO + 5.8, ACHOO + 5.4, t)) } else { 0.0 };
        (if t < ACHOO + 0.02 { smooth(DOWN - 0.5, DOWN, t) } else { 0.0 }, hat)
    }
    /// How big it looks: it comes from afar, and goes far away.
    fn size(&self) -> f32 {
        smooth(0.0, 1.0, self.t) * smooth(self.end() - 0.9, self.end() - 2.4, self.t)
    }
    /// Its way through the air, for the side on the right; heights from the eyes of the duck.
    fn route(&self, t: f32) -> Vec3 {
        let u = t - ACHOO;
        let at = if u < 0.0 {
            way(t, &[
                (0.0, vec3(1.30, 0.85, -1.2)),
                (0.9, vec3(1.05, 0.60, 0.0)),
                (1.6, vec3(0.45, 0.95, 0.5)),
                (2.3, vec3(-0.45, 0.77, 0.7)),
                (2.9, vec3(-0.95, 0.30, 0.8)),
                (3.5, vec3(-0.60, 0.10, 1.2)),
                (4.0, vec3(-0.12, 0.25, 1.1)),
            ])
        } else if self.hat {
            way(u, &[
                (0.0, vec3(-0.10, 0.10, 0.9)),
                (0.35, vec3(-0.95, 0.45, 1.0)),
                (0.8, vec3(-1.05, 0.90, 0.6)),
                (1.4, vec3(-0.35, 1.10, 0.2)),
                (5.4, vec3(0.0, 1.00, 0.2)),
                (6.1, vec3(0.45, 1.00, 0.4)),
                (6.9, vec3(0.95, 0.70, 0.2)),
                (8.6, vec3(1.35, 1.10, -1.6)),
            ])
        } else {
            way(u, &[
                (0.0, vec3(-0.10, 0.10, 0.9)),
                (0.35, vec3(-0.95, 0.45, 1.0)),
                (0.9, vec3(-1.05, 0.80, 0.6)),
                (1.7, vec3(-0.10, 1.05, 0.4)),
                (2.6, vec3(0.80, 0.70, 0.3)),
                (3.4, vec3(1.05, 0.55, 0.0)),
                (4.7, vec3(1.35, 1.10, -1.6)),
            ])
        };
        at + Vec3::Y * look::EYE[1]
    }
}

impl Act for Butterfly {
    fn name(&self) -> &'static str {
        "butterfly"
    }
    fn room(&self) -> Room {
        Room { left: 1.85, right: 1.85, up: 3.0, ..Room::default() }
    }
    fn pace(&self) -> f32 {
        let (beak, hat) = self.sits();
        if beak.max(hat) > 0.99 { 30.0 } else { 60.0 }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.off += dt / 0.7;
        self.flap = 0.6 - 0.5 * (self.off * 5.0 * TAU).cos();
        self.off < 1.0 && self.size() > 0.05
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // `s`: the side it comes from.
        let (t, before, s) = self.take.roll(c);
        let (dt, hat) = (t - before, self.hat);
        self.t = t;
        let at = |x: f32| t >= x && before < x;

        // The butterfly. It cannot fly straight.
        let (on, up) = self.sits();
        let was = self.air;
        self.air = self.route(t);
        let sway = 1.0 - smooth(0.3, 0.0, (t - ACHOO).abs());
        self.air += vec3(0.05 * osc(t, 1.3), 0.06 * osc(t, 1.9) + 0.03 * osc(t + 0.3, 3.1), 0.0) * sway;
        self.air.x *= s;
        let speed = if dt > 0.0 && was != Vec3::ZERO { (self.air - was) / dt } else { Vec3::ZERO };
        glide(&mut self.bank, (-0.45 * speed.x).clamp(-0.75, 0.75), 0.09, dt);
        let calm = on.max(up);
        self.beat = (self.beat + dt * 6.0 * (1.0 - calm)).fract();
        // Every beat of its wings lifts it a little.
        self.air.y += 0.030 * (self.beat * TAU).sin() * (1.0 - calm);
        let flying = 0.62 - 0.58 * (self.beat * TAU).cos();
        let sitting = 0.80 - 0.45 * ((t - DOWN) * 0.42 * TAU).cos();
        // It opens them wide when its perch begins to sway. Before that they tickle the beak.
        let wide = hold(t - ITCH - 0.45, PHEW - ITCH, 0.25, 0.5);
        let tickle = hold(t - ITCH + 0.05, 0.5, 0.05, 0.1) * (0.5 + 0.5 * osc(t, 9.0));
        self.flap = flying + ((sitting + (0.12 - sitting) * wide - tickle * 0.5) - flying) * calm;

        // The duck: eyes first, then the head, then the body.
        let p = &mut *c.pose;
        let to = self.air.truncate() - vec2(0.0, look::EYE[1] + 0.15);
        let sees = smooth(0.45, 0.60, t);
        // On its head it cannot see it: it looks for it left and right.
        let u = t - ACHOO;
        let lost = if hat { hold(u - 1.3, 4.3, 0.2, 0.25) } else { 0.0 };
        let hunt = vec2(k!(u; 1.5 0, 1.75 -1, 2.7 -1, 3 1, 3.9 1, 4.25 0) * s, 0.0);
        let to = (vec2((to.x / 0.95).clamp(-1.0, 1.0), (to.y / 0.8).clamp(-1.0, 1.0)) * sees).lerp(hunt, lost) * smooth(self.end() - 0.9, self.end() - 1.6, t);
        glide(&mut self.eyes.x, to.x, 0.03, dt);
        glide(&mut self.eyes.y, to.y, 0.03, dt);
        glide(&mut self.head.x, to.x, 0.11, dt);
        glide(&mut self.head.y, to.y, 0.11, dt);
        let free = 1.0 - on;
        p.face.look = [self.eyes.x * free, self.eyes.y * 0.9 * free];
        p.head = vec3(0.26 * self.head.y, 0.50 * self.head.x, -0.10 * self.head.x) * free;
        p.yaw = 0.16 * self.head.x * free;
        p.lean = vec3(0.04 * self.head.y, 0.0, -0.03 * self.head.x) * free;
        p.crane.y = 0.05 * sees * free * smooth(ACHOO + 1.0, ACHOO, t);
        let wonder = hold(t - 0.5, DOWN - 0.6, 0.15, 0.3);
        p.beak = 0.14 * wonder;
        p.face.smile = 0.25 + 0.45 * wonder;
        for e in &mut p.face.eye {
            e.size = 1.0 + 0.05 * wonder;
        }
        p.curious = 1.0 - sees;

        // It has sat down: not a feather moves. It turns to us, so that we see its eyes meet.
        let hush = smooth(DOWN - 0.15, DOWN + 0.1, t) * smooth(ACHOO + 0.02, ACHOO, t);
        let turn = -s * smooth(DOWN - 0.9, DOWN, t) * smooth(ACHOO + 0.5, ACHOO + 0.1, t);
        let close = smooth(DOWN - 0.6, DOWN - 0.1, t) * smooth(ACHOO + 0.02, ACHOO, t);
        // Do you see that? Later: did you see that?
        let us = hold(t - DOWN - 0.95, 0.75, 0.05, 0.05).max(smooth(PHEW + 0.1, PHEW + 0.2, t));
        let dip = k!(t; 4.1 0, 4.25 1, 4.5 -0.3, 4.75 0);
        p.yaw += 0.06 * turn;
        p.head += vec3(-0.07 * dip, 0.05 * turn, 0.0);
        p.face.cross = 2.6 * close * (1.0 - us);
        p.face.look[1] -= 0.6 * close * (1.0 - us);
        // Tense, with all the air it can hold.
        let itch = k!(t; 6.6 0, 6.85 0.45, 7 0.30, 7.4 1, 7.75 1, 8.05 0);
        let (relief, proud) = (smooth(PHEW, PHEW + 0.35, t) * hush, smooth(PROUD - 0.1, PROUD + 0.15, t) * hush);
        let tense = hush * (1.0 - relief);
        let sigh = k!(t; 7.8 0, 8.15 1, 8.6 0.8, 9 0.2, 9.5 0);
        p.life = 1.0 - hush;
        p.breath = tense;
        p.squash = 1.0 + 0.035 * tense - 0.07 * sigh;
        p.cheek = [0.39 * tense * (1.0 - 0.7 * itch); 2];
        p.face.blush = 0.7 + 0.6 * tense;
        wings(p, 0.36 * tense + 0.16 * itch - 0.10 * sigh, 0.0);
        p.lean.z += 0.005 * osc(t, 11.0) * smooth(DOWN + 0.8, ITCH, t) * tense;
        p.head.x += 0.26 * itch - 0.10 * sigh;
        p.head.z += 0.16 * proud * s;
        p.crane.y += 0.03 * tense + 0.03 * itch - 0.03 * sigh;
        p.beak += 0.30 * itch + 0.16 * sigh;
        for e in &mut p.face.eye {
            e.size = 1.0 + 0.06 * wonder.max(tense * (1.0 - itch));
            (e.upper, e.lower) = (1.0 - 0.62 * itch, 1.0 - 0.95 * itch);
        }
        let shut = k!(t; 7.85 0, 8.05 1, 8.55 1, 8.75 0);
        for e in &mut p.face.eye {
            e.upper += (-0.74 - e.upper) * shut;
            e.lower += (1.0 - e.lower) * shut;
        }
        (p.face.brow, p.face.worry) = (0.9 * smooth(ITCH, ITCH + 0.3, t).max(us * (1.0 - relief)) * tense, 1.0);
        p.face.smile += 0.6 * relief.max(proud);
        if at(PHEW + 0.25) {
            c.fx.pop(Bit::Breath, near(p, Node::Beak, vec3(0.0, -0.05, 0.1)), c.rng);
        }
        let p = &mut *c.pose;

        // Tshi! Quite a small one, after all.
        if t >= ACHOO {
            p.head.x += k!(u; 0 0.05, 0.08 -0.36, 0.24 -0.30, 0.5 0);
            p.crane.z += k!(u; 0 0, 0.08 0.09, 0.4 0);
            p.beak = p.beak.max(k!(u; 0 0.2, 0.06 0.7, 0.2 0.2, 0.36 0));
            p.squash *= k!(u; 0 1.02, 0.08 0.92, 0.34 1.03, 0.55 1);
            wings(p, k!(u; 0 0.05, 0.10 0.55, 0.42 0.05, 0.6 0), 0.0);
            p.tail.y = 0.6 * hold(u, 0.4, 0.05, 0.3);
            if u < 0.36 {
                p.face.eye = [Eye::SQUEEZE; 2];
                p.face.smile = 0.0;
            }
            // Oh! Is it all right?
            let oh = hold(u - 0.36, if hat { 1.2 } else { 1.9 }, 0.06, 0.5);
            for e in &mut p.face.eye {
                e.size += 0.07 * oh;
            }
            (p.face.brow, p.face.worry) = (0.9 * oh, 1.0);
            p.beak = p.beak.max(0.12 * oh);
        }
        if at(ACHOO) {
            c.soft.bounce(-1.3);
            c.soft.kick(Node::Beak, vec3(0.0, -0.6, 0.6));
        }
        if at(ACHOO + 0.07) {
            for _ in 0..2 {
                c.fx.pop(Bit::Breath, near(c.pose, Node::Beak, vec3(0.0, -0.08, 0.1)), c.rng);
            }
        }
        if at(DOWN + 1.5) {
            c.fx.pop(Bit::Sweat, near(c.pose, Node::Head, vec3(0.50 * s, 0.12, 0.3)), c.rng);
        }
        if at(DOWN - 0.02) {
            c.soft.kick(Node::Beak, vec3(0.0, -0.5, 0.0));
        }

        if hat {
            c.score(before, t, SCORE);
        }
        let p = &mut *c.pose;
        if hat {
            // It has looked for it everywhere, all but in one place. Well, gone.
            let puzzled = hold(u - 1.5, 4.0, 0.3, 0.3);
            (p.face.brow, p.face.worry) = (p.face.brow.max(0.7 * puzzled), 1.0);
            let shrug = k!(u; 4.35 0, 4.55 1, 5.05 1, 5.4 0);
            wings(p, 0.62 * shrug, 0.10 * shrug);
            p.head.z -= 0.13 * shrug * s;
            p.squash -= 0.03 * k!(u; 4.25 0, 4.45 1, 4.7 0);
            p.crane.y -= 0.03 * shrug;
        }

        // Bye-bye.
        let bye = self.end() - 4.2;
        let q = (s < 0.0) as usize;
        let a = k!(t - bye; 0 0, 0.18 -0.12, 0.5 1, 2.5 1, 3 0);
        let w = osc(t - bye - 0.45, 2.2) * hold(t - bye - 0.45, 2.0, 0.15, 0.3);
        p.wing[q].raise += crate::acts::keys::UP * a + 0.36 * w;
        p.wing[q].swing -= 0.10 * a;
        p.head.z += (-0.08 * a + 0.03 * w) * s;
        p.lean.z += 0.06 * a * s;
        let glad = a.max(0.0);
        p.face.smile += 0.5 * glad;
        grin(p, k!(t - bye; 0.5 0, 0.9 0.9, 2.2 0.9, 2.7 0));
        if t > self.end() { Flow::Done } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let (on, up) = self.sits();
        let size = self.size() * (0.80 - 0.08 * on);
        if size < 0.02 {
            return;
        }
        let place = if self.off > 0.0 {
            let mut p = sized(self.seen.get(), 1.0 - smooth(0.2, 1.0, self.off));
            p.translation += Vec3A::new(0.5 * self.take.side, 0.9, 0.0) * self.off;
            p
        } else {
            // Blown away: head over heels.
            let u = self.t - ACHOO;
            let tumble = if u > 0.0 { TAU * 2.0 * (1.0 - (1.0 - (u / 0.85).min(1.0)).powi(2)) * self.take.side } else { 0.0 };
            let fly = Affine3A::from_rotation_translation(Quat::from_rotation_z(self.bank + tumble) * Quat::from_rotation_x(-0.30), self.air);
            // On its perch it sits half sideways and leans: so one of its wings always shows us its face, and we never look
            // at nothing but the edges of them, not even when they are shut. (On the head it stays so, whichever way that turns.)
            let side = self.take.side;
            let turned = Quat::from_rotation_z(0.70 * side) * Quat::from_rotation_y(0.85 * side);
            let beak = shifted(rig.hook(Hook::Beak), vec3(0.0, 0.115, 0.015), Quat::from_rotation_x(0.12) * turned);
            let top = rig.hook(Hook::Crown).transform_point3(vec3(0.10 * side, 0.10, 0.10));
            let crown = Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.2) * turned, top);
            let place = between(&between(&fly, &beak, on), &crown, up);
            self.seen.set(place);
            place
        };
        toys::butterfly(rig, &sized(place, size), self.flap, cam);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::util::Now;

    /// As long as it sits there, on the beak and on the head, one can tell what it is: its wings never look like two blades,
    /// for it is never twice as long as it is wide, and we always see the spots on them.
    #[test]
    fn it_stays_a_butterfly_when_it_folds_its_wings() {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };
        for (side, hat) in [(1.0, false), (-1.0, false), (1.0, true), (-1.0, true)] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Butterfly { take: Take { side, rate: 1.0 }, ..Butterfly::new(hat) }), 0.0);
            for i in 1..=(30.0 * (ACHOO + 5.3)) as i32 {
                let t = i as f32 / 30.0;
                p.tick(1.0 / 30.0, now.later(t as f64));
                let sits = if hat { t > ACHOO + 2.0 } else { (DOWN + 0.05..ACHOO).contains(&t) };
                if !sits || i % 3 > 0 {
                    continue;
                }
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let px = f.body.px.to_vec();
                let on = p.rig.fronts(w, h, |_, _, paint| [paint.is_some() as u8 as f32; 3]);
                let its: Vec<usize> = (0..w * h).filter(|i| on[*i][0] > 128).collect();
                let spots = its.iter().filter(|i| px[**i][0] > 215).count();
                // How far its pixels are from their middle, along it and across.
                let at: Vec<Vec2> = its.iter().map(|i| vec2((i % w) as f32, (i / w) as f32)).collect();
                let mid = at.iter().sum::<Vec2>() / at.len() as f32;
                let [a, b, c] = at.iter().map(|q| *q - mid).fold([0.0; 3], |[a, b, c], d| [a + d.x * d.x, b + d.x * d.y, c + d.y * d.y]);
                let r = ((a - c) * 0.5).hypot(b);
                let shape = (((a + c) * 0.5 - r) / ((a + c) * 0.5 + r)).sqrt();
                assert!(shape > 0.5 && spots > 15, "side {side}, {t:.1} s: it is {shape:.2} times as wide as long, and {spots} pixels of its spots are seen");
            }
        }
    }
}
