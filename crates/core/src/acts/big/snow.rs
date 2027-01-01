//! It snows. With a pair of tongs it makes small ducks of snow, two on each side. There is just room for one more in the
//! middle, and it knows who that is. (Find the duck.)
use super::{fetch, sized, Set, Take, Things, FETCH};
use crate::acts::keys::{k, osc, wig};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::pose::Pose;
use crate::props::toys::{self, TONGS};
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};

/// Seconds of the film. The snow has made little heaps; it presses a duck out of each, faster and faster.
const PRESS: [f32; 4] = [2.45, 3.50, 4.70, 5.55];
/// The tongs are put away. It counts: two, and two. An idea! It sits down between them, and is of snow.
const AWAY: f32 = 6.5;
const COUNT: f32 = 7.7;
const IDEA: f32 = 9.0;
const DOWN: f32 = 9.5;
/// It looks at us: well? Something tickles. That was the end of the others.
const WELL: f32 = 11.3;
const ITCH: f32 = 12.4;
const CHOO: f32 = 13.6;
/// Oh. Now what? It falls over, too: nobody has seen anything.
const PEEP: f32 = 14.4;
const FALL: f32 = 15.9;
const UP: f32 = 17.7;
const END: f32 = 18.8;
/// Seldom, the others look at it when it does not look at them. So much longer it sits there.
const STARE: f32 = 3.0;
/// What is heard then: snow creaks when they turn, and more quickly when they turn back.
const STARES: &[(f32, Sound, f32, f32)] = &[
    (0.12, Crunch, 1.30, 0.50), (0.30, Crunch, 1.15, 0.50), (0.95, Crunch, 1.80, 0.40), (1.28, Crunch, 1.30, 0.50), (1.63, Crunch, 1.80, 0.40), (2.25, Crunch, 1.90, 0.50),
];

/// What is heard (`Ctx::score`): snow squeezed, and a duck comes out of the tongs, four times; an idea; it plumps down; the
/// sneeze, which begins 0.43 s before it bursts out; it falls over; is up again, and shakes itself.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.45, Pop, 1.3, 0.40), (PRESS[0], Crunch, 0.80, 0.60), (PRESS[0] + 0.24, Plop, 1.00, 0.80), (PRESS[1], Crunch, 0.84, 0.60),
    (PRESS[1] + 0.24, Plop, 1.12, 0.80), (PRESS[2], Crunch, 0.80, 0.60), (PRESS[2] + 0.24, Plop, 1.26, 0.80), (PRESS[3], Crunch, 0.84, 0.60),
    (PRESS[3] + 0.24, Plop, 1.50, 0.80), (IDEA, Peep, 1.2, 0.70), (DOWN + 0.10, Thud, 0.95, 0.70), (CHOO - 0.43, Sneeze, 1.0, 0.80),
    (FALL + DROP, Thud, 1.0, 0.70), (UP + 0.30, Shake, 1.0, 0.65), (UP + 0.36, Step, 1.0, 0.65),
];
/// Where they stand, times the side: outside, inside; and on the other side.
const PLACES: [f32; 4] = [1.52, 0.96, -0.96, -1.52];
const ROW: f32 = 0.62;
/// How far they reach on either side, when they have fallen over.
const WIDE: f32 = 2.27;

#[derive(Default)]
pub struct Snow {
    take: Take,
    set: Set,
    t: f32,
    /// The others will look at it: for so long the clock behind that stands still.
    late: f32,
    tongs: bool,
    things: Things,
}

/// The tip of its beak on the stage.
fn tip(p: &Pose) -> Vec3 {
    Rig::place(p, look::NODES[Node::Beak as usize].0)
}

/// Bows until the tip of its beak is so high.
fn bow(p: &mut Pose, high: f32, k: f32) {
    let to = lerp(tip(p).y, high, k);
    for _ in 0..3 {
        let e = 0.02;
        let more = Pose { lean: p.lean - vec3(e, 0.0, 0.0), head: p.head - vec3(0.45 * e, 0.0, 0.0), ..*p };
        let down = (tip(p).y - tip(&more).y) / e;
        let by = (tip(p).y - to) / down.max(0.3);
        p.lean.x -= by;
        p.head.x -= 0.45 * by;
    }
}

impl Snow {
    pub fn new(watched: bool) -> Self {
        Snow { late: if watched { STARE } else { 0.0 }, ..Snow::default() }
    }
    /// The time of the film, without the stare in between.
    fn film(&self) -> f32 {
        let from = WELL + 0.9;
        if self.t < from { self.t } else { (self.t - self.late).max(from) }
    }
    /// How far the others have turned to it, on the right of the picture and on the left (0 to 1), and where it looks
    /// meanwhile.
    fn stare(&self) -> ([f32; 2], f32) {
        let u = self.t - WELL - 0.9;
        if self.late == 0.0 || !(0.0..self.late).contains(&u) {
            return ([0.0; 2], 0.0);
        }
        // They turn slowly, and are back at once.
        (
            [k!(u; 0.10 0, 0.45 1, 1.62 1, 1.68 0, 2.30 0, 2.34 0), k!(u; 0.10 0, 0.45 1, 0.94 1, 1.00 0, 1.25 0, 1.55 1, 2.24 1, 2.30 0)],
            k!(u; 0.85 0, 0.93 -1, 1.50 -1, 1.60 1, 2.12 1, 2.24 0),
        )
    }
}

impl Act for Snow {
    fn name(&self) -> &'static str {
        "snow"
    }
    fn room(&self) -> Room {
        let wide = if self.film() > CHOO { 2.45 } else { 2.1 };
        Room { left: wide, right: wide, ..Room::default() }
    }
    /// The small ones shrink as well, whether it has the tongs or not.
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt);
        self.things.size() > 0.0
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.set.ready(c, &mut self.take, WIDE, WIDE) {
            return Flow::Stay;
        }
        let (now, _, s) = self.take.roll(c);
        let before = self.film();
        self.t = now;
        let t = self.film();
        let went = |a: f32| t >= a && before < a;
        let p = &mut *c.pose;
        p.curious = smooth(0.4, 0.0, t).max(smooth(END - 0.4, END, t));

        // It snows!
        self.tongs = fetch(p, if t < AWAY { t } else { AWAY + FETCH - t }, s);
        let wow = hold(t - 1.15, 0.95, 0.2, 0.25);
        p.head += vec3(0.20 * wow, 0.16 * s * wow * osc(t - 1.15, 0.8), 0.0);
        p.face.look = [0.0, 0.7 * wow];
        p.face.smile = 0.5;
        // (It holds something in its beak.)
        mien::HAPPY.strong(0.7).shut().under(p, wow);

        // To every heap with a hop; down; squeeze; up.
        let (mut from, mut busy, mut turns, mut turned) = (0.0, 0.0f32, 0.0f32, 0.0);
        for (a, x) in PRESS.into_iter().zip(PLACES).chain([(AWAY + 0.42, 0.0)]) {
            // It stands a little nearer to the middle than what it bows to.
            let to = if x == 0.0 { 0.0 } else { x - 0.66 * x.signum() };
            let u = part(a - 0.60, a - 0.26, t);
            p.at += vec2(s * (to - from) * smooth(0.0, 1.0, u), 0.12 * bump(u));
            p.squash += 0.04 * (bump(u) - bump(part(a - 0.29, a - 0.06, t)));
            from = to;
            if x == 0.0 {
                continue;
            }
            let on = hold(t - a + 0.32, 0.80, 0.24, 0.22);
            busy = busy.max(on);
            let turn = x.signum() * hold(t - a + 0.5, 0.92, 0.24, 0.20);
            turns = if turn.abs() > turns.abs() { turn } else { turns };
            let hard = hold(t - a, 0.26, 0.05, 0.10);
            p.squash -= 0.05 * hard;
            p.cheek = p.cheek.map(|v| v + 0.12 * hard);
            for e in &mut p.face.eye {
                e.lower -= 0.7 * hard;
            }
            p.tail.x += wig(t, 6.0, a + 0.3, a + 0.6) * 0.6;
            p.head.y += 0.62 * s * (turns - std::mem::replace(&mut turned, turns));
            bow(p, TONGS + 0.04, on);
        }
        p.face.look[1] -= 0.8 * busy;
        // It holds them in its beak.
        p.beak += 0.10 * smooth(0.5, 0.6, t) * smooth(AWAY + 0.60, AWAY + 0.50, t);

        // Two there, and two there. And in the middle...?
        let count = |a: f32| hold(t - a, 0.58, 0.14, 0.14);
        let (one, two) = (count(COUNT), count(COUNT + 0.60));
        p.head += vec3(-0.12 * (one + two) - 0.05 * (one + two) * osc(t - COUNT, 3.4), 0.55 * s * (one - two), 0.0);
        p.face.look = [p.face.look[0] + 0.8 * s * (one - two), p.face.look[1] - 0.5 * (one + two)];
        let idea = hold(t - IDEA, DOWN - IDEA, 0.10, 0.15);
        p.crane.y += 0.06 * idea;
        p.squash += 0.05 * idea;
        mien::HAPPY.strong(0.7).under(p, idea);

        // Down it sits, and is as they are: small eyes, and nothing moves.
        let sits = smooth(DOWN, DOWN + 0.22, t) * smooth(UP + 0.25, UP, t);
        let ice = smooth(DOWN + 0.30, DOWN + 0.55, t) * smooth(CHOO - 0.75, CHOO - 0.95, t);
        p.at.y += 0.14 * bump(part(DOWN - 0.16, DOWN + 0.10, t));
        p.squash += -0.13 * sits + k!(t - DOWN; 0.08 0, 0.16 -0.06, 0.32 0.03, 0.46 0);
        p.hips.y -= 0.05 * sits;
        for f in &mut p.foot {
            f.at.z -= 0.34 * sits;
        }
        for w in &mut p.wing {
            w.raise -= 0.10 * sits;
        }
        p.life = 1.0 - smooth(DOWN, DOWN + 0.2, t) * smooth(UP, UP + 0.4, t);
        for e in &mut p.face.eye {
            e.size -= 0.30 * ice;
        }
        p.face.smile = lerp(p.face.smile, 0.15, ice);
        // Well? Do you see me?
        let (_, eyes) = self.stare();
        let well = hold(t - WELL, 0.75, 0.05, 0.08);
        p.face.look[0] += eyes + 0.9 * s * hold(t - WELL + 0.02, 0.36, 0.04, 0.04) - 0.9 * s * hold(t - WELL - 0.36, 0.36, 0.04, 0.04);
        p.face.smile += 0.6 * well * smooth(0.45, 0.6, t - WELL);

        // It must not... It must not...
        let itch = hold(t - ITCH, CHOO - ITCH, 0.15, 0.08);
        let up = k!(t - ITCH; 0.35 0, 0.55 0.35, 0.68 0.25, 0.88 0.75, 0.98 0.65, 1.15 1, 1.20 1);
        p.face.cross = 2.4 * itch;
        p.beak += 0.30 * up * itch + 0.05 * itch * osc(t, 7.0);
        p.head.x += 0.26 * up * itch;
        p.lean.x += 0.05 * up * itch;
        p.breath = up * itch;
        p.squash += 0.05 * up * itch;
        let u = t - CHOO;
        let choo = k!(u; -0.02 0, 0.06 1, 0.22 0.8, 0.55 0);
        p.head.x -= 0.30 * choo;
        p.lean.x -= 0.10 * choo;
        p.squash -= 0.10 * choo;
        p.beak += 0.75 * k!(u; 0 0, 0.04 1, 0.16 0.6, 0.34 0);
        for w in &mut p.wing {
            w.raise += 0.55 * choo;
        }
        if (-0.10..PEEP - CHOO).contains(&u) {
            p.face.eye = [Eye::SQUEEZE; 2];
        }
        if went(CHOO) {
            c.soft.bounce(-1.4);
        }
        // Powder flies where they come down.
        for x in PLACES {
            if went(tips(x) + DROP) {
                for i in 0..4 {
                    c.fx.pop(Bit::Crumb(0xDCEAF8), vec2((x + (0.20 + 0.10 * i as f32) * x.signum()) * s, 0.06), c.rng);
                }
            }
        }

        // One eye. That side; the other side. Oh dear. It looks at us.
        let i = (s < 0.0) as usize;
        if t > PEEP && t < FALL + 0.6 {
            p.face.eye[1 - i].upper -= 1.72 * smooth(PEEP + 0.42, PEEP + 0.30, t);
            p.face.look[0] += s * k!(t - PEEP; 0.05 0, 0.14 0.9, 0.45 0.9, 0.58 -0.9, 0.92 -0.9, 1.04 0);
            p.head.y += 0.20 * s * k!(t - PEEP; 0.10 0, 0.22 1, 0.45 1, 0.62 -1, 0.92 -1, 1.08 0);
        }
        mien::SURPRISED.shut().under(p, hold(t - PEEP, FALL - PEEP, 0.1, 0.05));
        // And over it goes, as stiff as they.
        // It turns around its middle, which comes down as far as its side is nearer to that than its feet are.
        let over = 1.36 * falls(t - FALL) * smooth(UP + 0.32, UP, t);
        let mid = 0.93 * p.squash;
        (p.roll, p.pivot) = (-s * over, mid);
        // It lies on that wing.
        p.wing[i].raise -= 0.32 * over;
        p.at += vec2(0.80 * s * over.sin(), ((mid * over.cos()).powi(2) + (0.76 * over.sin()).powi(2)).sqrt() - mid);
        if t > FALL + 0.1 && t < UP + 0.1 {
            let shut = smooth(FALL + 0.55, FALL + 0.7, t);
            for e in &mut p.face.eye {
                e.size -= 0.30 * (1.0 - shut);
                e.upper -= 1.72 * shut;
            }
        }
        if went(FALL + DROP) {
            c.soft.bounce(-0.9);
        }

        // Up again, and shakes itself.
        p.at.y += 0.20 * bump(part(UP, UP + 0.36, t));
        let shake = wig(t, 7.0, UP + 0.30, UP + 0.85);
        p.head.y += 0.22 * shake;
        p.lean.z += 0.03 * shake;

        c.score(before, t, SCORE);
        if self.late > 0.0 {
            let u = now - WELL - 0.9;
            c.score(u - c.dt * self.take.rate, u, STARES);
        }
        for x in PLACES {
            if went(tips(x) + DROP) {
                c.sound(Thud, 1.35 + 0.08 * x, 0.35);
            }
        }
        if t > END { self.set.over(c) } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let (t, s) = (self.film(), self.take.side);
        let (stare, _) = self.stare();
        for (i, (x, a)) in PLACES.into_iter().zip(PRESS).enumerate() {
            let x = x * s;
            // They sink into the ground when all is over.
            let there = smooth(UP + 0.75, UP + 0.35, t) * self.things.size();
            if there < 0.02 {
                continue;
            }
            let own = Affine3A::from_translation(vec3(x, 0.0, ROW));
            if t < a + 0.20 {
                let grown = smooth(0.7 + 0.16 * i as f32, 1.7 + 0.16 * i as f32, t);
                // Squeezed together, it is no longer to be seen.
                let k = grown * smooth(a, a - 0.06, t) * there;
                if k > 0.02 {
                    toys::heap(rig, &(own * Affine3A::from_scale(vec3(k, k * k, k))), cam);
                }
                continue;
            }
            // Out of the tongs with a little start; the duck makes the ground tremble; it sneezes them over.
            let side = x.signum();
            let high = k!(t - a - 0.26; 0 0.9, 0.09 1.12, 0.20 0.95, 0.32 1) + k!(t - DOWN; 0.12 0, 0.19 0.12, 0.30 -0.05, 0.42 0);
            let over = 1.50 * falls(t - tips(x));
            let turn = -side * 1.15 * stare[(x < 0.0) as usize];
            let place = own
                * Affine3A::from_translation(vec3(side * 0.13, 0.0, 0.0))
                * Affine3A::from_rotation_z(-side * over)
                * Affine3A::from_translation(vec3(-side * 0.13, 0.0, 0.0))
                * Affine3A::from_rotation_y(turn)
                * Affine3A::from_scale(vec3(1.0 / high.sqrt(), high, 1.0 / high.sqrt()) * there);
            toys::snow_duck(rig, &place, cam);
        }
        if self.tongs {
            let beak = rig.hook(Hook::Beak);
            let (mut at, mut open) = (Vec3::from(beak.translation) + vec3(0.0, -0.05, 0.06), 0.0f32);
            for (x, a) in PLACES.into_iter().zip(PRESS) {
                let on = hold(t - a + 0.12, 0.42, 0.10, 0.12);
                at = at.lerp(vec3(x * s, TONGS, ROW), on);
                open = open.max(k!(t - a; -0.55 0, -0.36 1, -0.14 1, -0.02 0, 0.22 0, 0.36 1, 0.52 1, 0.68 0));
            }
            let swing = 0.10 * osc(t, 1.3) * smooth(1.0, 1.3, t);
            let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.35 * swing), at);
            toys::tongs(rig, &self.things.put(0, sized(place, 1.0)), open, cam);
        }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        self.snows(c, cam, false);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let (t, s) = (self.film(), self.take.side);
        let there = smooth(1.0, 1.8, t) * smooth(UP + 0.75, UP + 0.35, t) * self.things.size();
        for x in PLACES {
            let over = falls(t - tips(x));
            let mid = cam.at(vec3((x + 0.34 * x.signum() * over) * s, 0.0, ROW));
            toys::stands(c, mid, (0.21 + 0.06 * over) * cam.unit, there);
        }
        self.snows(c, cam, true);
    }
}

impl Snow {
    fn snows(&self, c: &mut Canvas, cam: &Cam, near: bool) {
        let much = smooth(0.0, 1.0, self.t) * smooth(DOWN + 0.5, DOWN - 1.5, self.film()) * self.things.size();
        if much > 0.02 {
            toys::flakes(c, cam, self.t, much, near);
        }
    }
}

/// Something stiff falls over: slowly at first; it comes up once more a little. 0 stands, 1 lies.
fn falls(u: f32) -> f32 {
    if u < DROP { (u.max(0.0) / DROP).powi(3) } else { 1.0 - 0.07 * bump((u - DROP) / 0.22) }
}
const DROP: f32 = 0.40;
/// When the one at `x` begins to fall: those next to the duck first.
fn tips(x: f32) -> f32 {
    CHOO + if x.abs() < 1.2 { 0.02 } else { 0.16 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_short_the_small_ones_do_not_vanish_at_once() {
        for t in [3.0, 8.0, 16.0] {
            let mut film = Snow { t, ..Snow::default() };
            assert!(film.pack(0.1) && film.pack(0.1), "{t}");
            assert!(!film.pack(0.2), "{t}");
        }
    }
}
