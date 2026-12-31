//! Half grown its voice breaks: held up there a while, the song turns into a whistle. That was somebody else. Then it sings with the spoon
//! before its beak, and the voice comes out where it can: at its feet. The third time it stays with whistling.
use super::{osc, smooth, Sing};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::pose::Pose;
use crate::rig::Rig;
use crate::synth::{Cue, Sound};
use crate::util::{glide, hold};
use glam::{vec2, vec3, Vec3};

/// The stick is in the upper quarter for so long: that is too much.
const HIGH: f32 = 0.75;
const HELD: f32 = 0.5;
const MOST: u32 = 3;
/// So long nobody sings; the last time it needs no longer than that to like it.
const LOOKS: f32 = 3.0;
const LIKES: f32 = 1.5;
/// And so many quacks later at the earliest it happens again.
const REST: u32 = 6;

#[derive(Default)]
pub struct Voice {
    pub half: bool,
    /// How often it has broken.
    pub times: u32,
    high: f32,
    /// Seconds since that; until it sings again.
    broke: Option<f32>,
    since: u32,
    /// The foot that sings.
    foot: usize,
    side: f32,
    /// The spoon is before its beak: 1.
    over: f32,
}
impl Voice {
    fn muffled(&self) -> bool {
        self.broke.is_none() && (1..MOST).contains(&self.times)
    }
    pub fn whistles(&self) -> bool {
        self.times >= MOST
    }
}

/// True: nobody sings just now.
#[optimize(size)]
pub fn breaks(s: &mut Sing, c: &mut Ctx, k: f32) -> bool {
    let dt = s.dt;
    let v = &mut s.voice;
    if !v.half {
        return false;
    }
    let Some(u) = &mut v.broke else {
        v.high = if k > HIGH && v.times < MOST && (v.times == 0 || v.since >= REST) { v.high + dt } else { 0.0 };
        if v.high > HELD {
            (v.high, v.since, v.times, v.broke) = (0.0, 0, v.times + 1, Some(0.0));
            v.side = if s.stick.x < 0.0 { -1.0 } else { 1.0 };
            // Gaaa -- eeeep.
            c.cues.push(Cue::sung(Sound::Ga, 1.35, 0.8));
            for (i, pitch) in [2.1, 2.6, 2.3].into_iter().enumerate() {
                c.cues.push(Cue { delay: 0.10 + 0.09 * i as f32, ..Cue::sung(Sound::Peep, pitch, 0.9 - 0.2 * i as f32) });
            }
            c.soft.bounce(1.6);
            for x in [-0.45, 0.45] {
                c.fx.pop(Bit::Star, vec2(x, 1.7), c.rng);
            }
        }
        return v.broke.is_some();
    };
    let was = *u;
    *u += dt;
    let now = |at: f32| *u >= at && was < at;
    let last = v.times >= MOST;
    if now(0.42) {
        c.sound(Sound::Plop, 1.6, 0.5);
    }
    if last && now(0.95) {
        for (i, pitch) in [1.56, 1.95, 2.35].into_iter().enumerate() {
            c.cues.push(Cue { delay: 0.13 * i as f32, ..Cue::sung(Sound::Peep, pitch, 0.7) });
        }
        c.fx.pop(Bit::Note, vec2(0.7, 1.4), c.rng);
    }
    if !last && now(1.60) && s.both.recite(c, "half") {
        s.words += 1;
    }
    let v = &mut s.voice;
    if v.broke.is_some_and(|u| u > if last { LIKES } else { LOOKS }) {
        v.broke = None;
        (s.beat, s.still) = (0.0, s.still.min(0.5));
    }
    s.tall.step(1.0, 4.0, 0.4, dt);
    face(&s.voice, c.pose, c.t);
    true
}

/// It is not to have been it.
#[optimize(size)]
fn face(v: &Voice, p: &mut Pose, t: f32) {
    let u = v.broke.unwrap_or(0.0);
    let squeals = smooth(0.42, 0.36, u);
    mien::STARTLED.looking(0.0, 0.6).put(p);
    p.beak = squeals;
    p.squash *= 1.0 + 0.16 * hold(u, 0.42, 0.03, 0.08);
    p.hips.x += 0.012 * osc(t, 19.0) * squeals;
    p.tuft.y += 0.5 * squeals;
    p.wing.iter_mut().for_each(|w| w.raise += 0.9 * squeals);
    p.curious = 0.0;
    p.life *= 0.3;
    if v.whistles() {
        // Oh. That is not bad at all.
        mien::SMUG.looking(0.3, 0.4).on(p, smooth(0.62, 0.80, u));
        p.face.purse = 0.9 * smooth(0.75, 0.90, u);
        return;
    }
    // Its cheeks are full of it. Left. Right.
    mien::SPEECHLESS.on(p, smooth(0.42, 0.50, u));
    p.cheek = [0.9 * hold(u - 0.42, 0.8, 0.05, 0.3); 2];
    let looks = -hold(u - 0.62, 0.48, 0.09, 0.09) + hold(u - 1.10, 0.48, 0.09, 0.09);
    mien::SURPRISED.looking(looks, 0.0).on(p, hold(u - 0.58, 1.02, 0.08, 0.08));
    p.head.y += 0.75 * looks;
    p.head.z += 0.06 * looks;
    // You.
    let you = hold(u - 1.58, 1.30, 0.14, 0.14);
    mien::HUFFY.looking(0.45 * v.side, 0.0).on(p, you);
    p.lean.x += 0.10 * you;
    p.head.y += 0.18 * v.side * you;
}

/// One quack of the song, the way it comes out now. (False: as ever.)
#[optimize(size)]
pub fn quacks(v: &mut Voice, c: &mut Ctx, pitch: f32) -> bool {
    v.since += 1;
    if v.whistles() {
        c.cues.push(Cue::sung(Sound::Peep, pitch * 1.75, 0.8));
        return true;
    }
    if !v.muffled() {
        return false;
    }
    v.foot ^= 1;
    c.cues.push(Cue::sung(Sound::Muffled, pitch * 1.25, 0.9));
    c.fx.pop(Bit::Note, vec2([0.45, -0.45][v.foot], 0.22), c.rng);
    true
}

/// Over how it looks when it sings: `open` as far as its beak would be.
#[optimize(size)]
pub fn sings(v: &Voice, p: &mut Pose, open: f32) {
    if v.whistles() {
        mien::SMUG.looking(0.0, 0.4).on(p, 0.85);
        p.beak = 0.10 * open;
        p.face.purse = 1.0;
        p.cheek = [0.35 * open; 2];
        p.head.x += 0.10;
    } else if v.muffled() {
        mien::SURPRISED.looking(0.5 * v.side, -0.6).on(p, 0.8);
        p.beak = 0.0;
        p.cheek = [0.85 * open; 2];
        // Out it comes, down there.
        let f = v.foot;
        p.swell.foot[f] += 0.62 * open;
        p.foot[f].pitch += 0.32 * open;
        p.foot[f].at.z += 0.16 * open;
        p.roll += [0.07, -0.07][f] * open;
    }
}
/// The spoon goes where it is needed: right before its beak, like a cork; or it points at whoever has done that.
#[optimize(size)]
pub fn spoon(v: &mut Voice, p: &Pose, sings: bool, dt: f32, bowl: &mut Vec3, down: &mut Vec3) {
    let on = f32::from(u8::from(sings && v.muffled()));
    glide(&mut v.over, on, 0.05, dt);
    if v.over > 0.01 {
        *bowl = bowl.lerp(Rig::place(p, look::JAW + vec3(0.0, 0.03, 0.42)), v.over);
        *down = down.lerp(vec3(0.55, -0.80, 0.05), v.over);
    }
    let u = v.broke.filter(|_| !v.whistles()).unwrap_or(0.0);
    let you = hold(u - 1.58, 1.30, 0.14, 0.14);
    if you > 0.0 {
        *bowl = bowl.lerp(vec3(0.30, 1.0, 1.60) + Vec3::Z * 0.12 * osc(u, 3.0), you);
        *down = down.lerp(vec3(0.30, -0.45, -0.85), you);
    }
}
