//! It practises flying, as it always does. This once it flies. Then it finds out.
use super::{near, sit, Take};
use crate::acts::keys::{k, osc, wig};
use crate::acts::{Act, Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{bump, hold, lerp, part, smooth};
use glam::vec3;
use std::f32::consts::TAU;

/// Seconds of the film. It stands up and beats its wings; that is where it usually stops. Not today.
const GOES: f32 = 0.40;
const LIFTS: f32 = 1.55;
/// One eye opens. The ground is down there! It shows us, with both wings; they are out, and no longer beating.
const PEEPS: f32 = 3.60;
const DOWN: f32 = 4.00;
const SHOWS: f32 = 4.75;
/// Oh.
const OH: f32 = 5.45;
const FALLS: f32 = 6.00;
const BUMP: f32 = 6.34;
/// Which of the two was it? Both. It could do that any time.
const LEFT: f32 = 7.35;
const PROUD: f32 = 8.75;
const END: f32 = 10.3;
/// So high it gets.
const HIGH: f32 = 0.85;
/// Beats a second.
const BEAT: f32 = 6.0;
/// What is heard (`Ctx::score`) besides its wings: how nice; an eye opens; so high; look at me! Not a sound. Down; both of them
/// can do it; of course they can.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (2.55, Hum, 1.1, 0.70), (2.95, Hum, 1.3, 0.70), (PEEPS, Tick, 1.5, 0.70), (DOWN, Peep, 0.90, 0.70), (SHOWS + 0.05, Proud, 1.15, 0.50), (FALLS, Slide, 1.1, 0.80),
    (BUMP, DuangBelly, 0.85, 0.65), (BUMP, Thud, 0.90, 0.50), (LEFT + 0.05, Flap, 1.4, 0.35), (LEFT + 0.67, Flap, 1.4, 0.35), (PROUD, Chuckle, 1.0, 0.70),
];

#[derive(Default)]
pub struct Fly {
    take: Take,
    t: f32,
}

impl Act for Fly {
    fn name(&self) -> &'static str {
        "flap"
    }
    fn pace(&self) -> f32 {
        if self.t < BUMP + 1.0 { 60.0 } else { 30.0 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let (t, before, s) = self.take.roll(c);
        self.t = t;
        let at = |x: f32| t >= x && before < x;
        let near_side = (s < 0.0) as usize;
        let p = &mut *c.pose;
        p.curious = smooth(0.3, 0.0, t).max(smooth(END - 0.4, END, t));

        // Down, up, and off it goes: for the first five beats it is what one has seen many times.
        let beats = smooth(GOES - 0.18, GOES + 0.08, t) * smooth(SHOWS + 0.10, SHOWS - 0.06, t);
        let hard = smooth(LIFTS - 0.35, LIFTS, t);
        for (i, w) in p.wing.iter_mut().enumerate() {
            let y = ((t - GOES) * BEAT - 0.06 * (i != near_side) as u8 as f32) * TAU;
            // (The way down is the quick one.)
            w.raise = beats * (0.92 + lerp(0.42, 0.50, hard) * (y + 0.45 * y.sin()).cos());
            w.swing = 0.10 * beats;
        }
        p.squash = k!(t; 0 1, 0.22 0.86, 0.48 1.10, 1.5 1.06, 3.6 1.03, 5.9 1.03, 6.1 1.12, 6.3 1.10);
        p.lean.x = 0.10 * beats;
        p.face.smile = 0.5;
        // It wants to. It wants to! With both eyes shut nobody can see how it is getting on.
        mien::KEEN.on(p, hold(t - 0.45, LIFTS - 0.45, 0.2, 0.05));
        mien::TICKLED.shut().on(p, hold(t - LIFTS + 0.03, PEEPS - LIFTS, 0.03, 0.03));
        p.cheek = [0.25 * hold(t - LIFTS + 0.1, PEEPS - LIFTS, 0.2, 0.2); 2];

        // Off the ground; back again; and up.
        let up = k!(t; 1.45 0, 1.62 0.07, 1.80 0, 2.00 0.16, 2.20 0.09, 3.30 0.80, 3.9 1, 4.75 1, 6.0 0.97);
        let fell = (t - FALLS).max(0.0);
        let high = up * HIGH + 0.022 * beats * hard * (((t - GOES) * BEAT - 0.30) * TAU).cos();
        p.at.y = if t < BUMP { (high - 0.5 * 15.0 * fell * fell).max(0.0) } else { 0.13 * bump(part(BUMP + 0.10, BUMP + 0.36, t)) };
        // Its feet do not know what to do up there.
        let air = smooth(0.03, 0.30, p.at.y);
        for (i, f) in p.foot.iter_mut().enumerate() {
            let z = [1.0, -1.0][i] * osc(t, 1.7) * smooth(OH, OH - 0.3, t);
            f.pitch += (-0.55 + 0.25 * z) * air;
            f.at += vec3(0.0, -0.02, 0.09 * z) * air;
        }
        p.roll = 0.035 * osc(t, 0.8) * air;

        // One eye; the ground; both eyes.
        if t > PEEPS && t < DOWN {
            let e = &mut p.face.eye[near_side];
            *e = mien::SURPRISED.face.eye[near_side];
            p.face.look = [0.0, -0.9];
        }
        let sees = hold(t - DOWN, SHOWS - DOWN + 0.05, 0.08, 0.12);
        mien::SURPRISED.looking(0.15 * s, -1.0).on(p, sees);
        p.head.x -= 0.22 * hold(t - PEEPS - 0.05, SHOWS - PEEPS, 0.18, 0.18);
        p.head.z += 0.06 * s * sees;
        // Look at me!
        let shows = hold(t - SHOWS, OH - SHOWS + 0.05, 0.10, 0.06);
        mien::HAPPY.on(p, shows);
        let out = smooth(SHOWS - 0.04, SHOWS + 0.12, t) * smooth(BUMP + 0.45, BUMP + 0.12, t);
        for w in &mut p.wing {
            w.raise += out * (1.25 + 0.18 * smooth(FALLS, FALLS + 0.16, t));
        }
        // Who is flying, then? It looks at one wing. It looks at us.
        let oh = smooth(OH - 0.02, OH + 0.05, t) * smooth(BUMP, BUMP - 0.03, t);
        mien::SURPRISED.looking(0.95 * s, -0.1).on(p, oh);
        mien::STARTLED.on(p, oh * smooth(FALLS - 0.30, FALLS - 0.22, t));
        p.head.y += 0.34 * s * hold(t - OH, 0.32, 0.08, 0.08);

        // Bump. As flat as a cake; there it sits.
        let flat = k!(t - BUMP; 0 0, 0.05 1, 0.13 0.9, 0.32 -0.35, 0.52 0.12, 0.7 0);
        p.squash -= 0.30 * flat;
        let sits = smooth(BUMP + 0.02, BUMP + 0.16, t) * smooth(PROUD + 0.05, PROUD - 0.22, t);
        sit(p, sits);
        mien::TICKLED.shut().on(p, hold(t - BUMP + 0.02, 0.62, 0.02, 0.05));
        // Its down comes sailing after it.
        let wonders = hold(t - BUMP - 0.62, LEFT - BUMP - 0.60, 0.08, 0.15);
        mien::SURPRISED.shut().strong(0.8).on(p, wonders);

        // This wing. That wing. Both of them!
        for (a, m) in [(LEFT, s), (LEFT + 0.62, -s)] {
            let looks = hold(t - a, 0.60, 0.12, 0.12);
            p.head.y += 0.46 * m * looks;
            p.head.x -= 0.10 * looks;
            mien::SURPRISED.shut().strong(0.6).looking(0.9 * m, -0.5).on(p, looks);
            p.wing[(m < 0.0) as usize].raise += 0.80 * looks + 0.12 * looks * osc(t, 5.0);
        }
        let proud = hold(t - PROUD, END - PROUD - 0.15, 0.22, 0.3);
        mien::SMUG.looking(0.0, 0.05).on(p, proud);
        p.squash += 0.05 * proud;
        p.crane.y += 0.05 * proud;
        p.head.x += 0.10 * proud;
        p.head.z -= 0.08 * s * proud;
        for w in &mut p.wing {
            w.raise += 0.42 * hold(t - PROUD - 0.05, 0.75, 0.15, 0.3);
        }
        p.at.y += 0.09 * bump(part(PROUD - 0.20, PROUD + 0.06, t));
        p.tail.x += wig(t, 5.0, PROUD + 0.2, END - 0.2) * 0.8;

        c.score(before, t, SCORE);
        // Every beat is heard, the hard ones more.
        let beat = |t: f32| ((t - GOES) * BEAT - 0.17).floor();
        if beats > 0.5 && beat(t) > beat(before) {
            c.sound(Flap, 1.0 + 0.06 * hard, 0.35 + 0.15 * hard);
        }
        if at(BUMP) {
            c.soft.bounce(-3.0);
            c.soft.kick(Node::Belly, vec3(0.0, -1.5, 0.0));
            for x in [-0.62, 0.62] {
                c.fx.pop(Bit::Puff, vec3(x, 0.08, 0.0).truncate(), c.rng);
            }
        }
        if at(FALLS + 0.12) {
            for x in [-0.45, 0.05, 0.50] {
                c.fx.pop(Bit::Feather, near(c.pose, Node::Head, vec3(x, 0.45, 0.0)), c.rng);
            }
        }
        if t > END { Flow::Done } else { Flow::Stay }
    }
}

#[cfg(test)]
mod tests {
    use crate::acts::by_name;
    use crate::acts::gloom::tests::apart;
    use crate::pet::{Area, Pet, Pointer};
    use crate::raster::Raster;
    use crate::util::Now;
    use glam::{vec2, Vec2};

    /// Up there somebody takes hold of it, also from below. It does not fall out of their fingers, and whether they only hold it or
    /// carry it off, its feet stay on its belly.
    #[test]
    fn it_can_be_taken_out_of_the_air() {
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut r = Raster::new(560, 560);
        let mut bad = vec![];
        for from in [3.9, 4.5, 5.8] {
            for grab in [vec2(0.05, 0.17), vec2(-0.05, 0.22), vec2(0.35, 0.22), vec2(-0.45, 0.30), vec2(0.05, 0.45), vec2(0.45, 1.2), vec2(0.0, 1.7)] {
                let mut p = Pet::new(23, start);
                p.memory.born = start.unix - 1e6;
                (p.settings.size, p.settings.talk) = (1, false);
                (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }], vec2(800.0, 700.0));
                p.come_home();
                p.mood.set(70.0);
                p.play(by_name("big", "fly").unwrap(), 0.0);
                let (from, mut at) = ((from * 60.0) as i32, Vec2::ZERO);
                for i in 1..=from + 100 {
                    p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                    let n = i - from;
                    if n == 0 {
                        // (Fingers feel for what has been drawn.)
                        p.frame();
                        at = p.spot - vec2(-grab.x, grab.y + p.pose.at.y) * p.unit();
                        assert!(p.pointer(Pointer::Down(at)), "{grab}: the finger does not meet it");
                    } else if n > 0 {
                        // Held for a moment, and then taken along, further up.
                        p.pointer(Pointer::Move(at + vec2(0.15, -1.3) * p.unit() * ((n - 25) as f32 / 25.0).clamp(0.0, 1.0)));
                        if p.doing() == "held" && p.pose.at.y < 0.7 {
                            bad.push(format!("held by {grab} it falls to {:.2} after {n} pictures", p.pose.at.y));
                        }
                        let gap = if n % 3 == 0 { apart(&mut p, &mut r) } else { 0.0 };
                        if gap > 4.0 {
                            bad.push(format!("held by {grab} its feet are {gap:.0} pixels off, {n} pictures later"));
                        }
                    }
                }
                assert_eq!(p.doing(), "carry", "{grab}");
            }
        }
        assert!(bad.is_empty(), "{} times, such as {:#?}", bad.len(), bad.iter().step_by(bad.len() / 20 + 1).collect::<Vec<_>>());
    }
}
