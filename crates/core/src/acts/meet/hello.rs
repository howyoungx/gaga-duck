//! Hello: another one every time, fit for the hour and for how long nobody was there. Mostly without a word; but the
//! first one of a day to remember says so (feast.rs).
use super::{gaze, may_talk, shake, toward, wave, wear, Act, Ctx, Feast, Flow, Room, BESIDE, TOP};
use crate::acts::keys::{k, osc, wig, wings, UP};
use crate::acts::walk::{Walk, RUN};
use crate::acts::{gesture, year};
use crate::fx::Bit;
use crate::lines::Say;
use crate::look;
use crate::mien;
use crate::mood;
use crate::pose::Pose;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, hold, part, smooth};
use glam::{vec2, vec3};
use std::f32::consts::TAU;

const DAY: f64 = 86_400.0;

/// Why it says hello.
#[derive(Clone, Copy)]
enum Why {
    /// The program has just been started.
    Start,
    /// Called out of hiding.
    Shown,
    /// Somebody is back at the computer after so many seconds.
    Back(f32),
    /// A film or a talk in full screen is over.
    Film,
    /// It is a day to remember, and they are here, but nobody has told them.
    Great,
    /// This one, please.
    Way(usize),
}

struct Way {
    name: &'static str,
    /// Seconds it takes.
    len: f32,
    /// What may be said along if it is asked for by its name (else the occasion decides), and when.
    say: Say,
    at: f32,
    /// When it lands or jumps, and how hard.
    shoves: &'static [(f32, f32)],
    /// When it can be heard: pitch, how loud. Softly: nobody has touched it.
    sounds: &'static [(f32, Sound, f32, f32)],
}

const fn way(name: &'static str, len: f32, say: Say, at: f32, shoves: &'static [(f32, f32)], sounds: &'static [(f32, Sound, f32, f32)]) -> Way {
    Way { name, len, say, at, shoves, sounds }
}

const WAYS: [Way; 15] = [
    // In the morning: with its tuft slept flat; stretching.
    way("drowsy", 3.9, Say::HelloMorning, 2.45, &[(2.18, 1.0)], &[(1.66, Sound::Shake, 1.0, 0.4), (2.4, Sound::Morning, 1.0, 0.4)]),
    way("stretch", 3.8, Say::HelloMorning, 2.4, &[(1.62, -1.2)], &[(2.35, Sound::Morning, 1.0, 0.4)]),
    // By day: comes running and cannot stop; looks the wrong way; jumps for joy.
    way("late", 4.0, Say::Hello, 3.05, &[], &[(3.05, Sound::Quack, 1.05, 0.4)]),
    way("behind", 3.4, Say::Hello, 2.35, &[(2.20, -2.0)], &[(2.20, Sound::Thud, 1.1, 0.25), (2.35, Sound::Chuckle, 1.0, 0.4)]),
    way("hop", 2.7, Say::Hello, 0.75, &[(0.48, -1.9)], &[(0.48, Sound::Thud, 1.1, 0.25), (0.75, Sound::Quack, 1.0, 0.4)]),
    // In the evening: makes itself comfortable; yawns.
    way("settle", 3.9, Say::HelloEvening, 2.3, &[(2.05, -1.1)], &[(2.3, Sound::Chuckle, 0.92, 0.4)]),
    way("yawn", 3.9, Say::HelloEvening, 2.4, &[], &[(0.32, Sound::Yawn, 1.0, 0.4)]),
    // Not seen for more than a day.
    way("long", 4.0, Say::LongTimeNoSee, 2.0, &[(3.72, -1.2)], &[(1.09, Sound::Surprise, 1.1, 0.25), (1.85, Sound::Quack, 1.1, 0.4), (2.2, Sound::Flap, 1.1, 0.4), (2.9, Sound::Flap, 1.15, 0.4)]),
    // Out of hiding: pops up; the wrong way round; tiny at first.
    way("pop", 2.3, Say::Unhide, 0.7, &[(0.42, -1.8)], &[(0.15, Sound::Pop, 1.0, 0.65), (0.75, Sound::Quack, 1.05, 0.5)]),
    way("wrong", 3.3, Say::Unhide, 2.45, &[(0.42, -1.4), (2.10, -1.6)], &[(0.15, Sound::Pop, 1.0, 0.65), (2.10, Sound::Thud, 1.1, 0.25), (2.45, Sound::Chuckle, 1.05, 0.75)]),
    way("tiny", 3.0, Say::Unhide, 2.2, &[(1.62, 1.2), (2.02, -1.8)], &[(0.15, Sound::Pop, 1.5, 0.55), (0.95, Sound::Peep, 1.2, 0.9), (1.88, Sound::Pop, 0.9, 0.65)]),
    // Back at the computer after ten minutes, half an hour, three hours. Nobody has asked: not a sound.
    way("eye", 2.9, Say::Returned, 1.7, &[], &[]),
    way("stand", 3.9, Say::Returned, 2.6, &[(2.32, -1.0)], &[]),
    way("jump", 4.0, Say::Returned, 2.7, &[(1.92, -2.0), (2.42, -2.2)], &[]),
    // The screen is free again. Not a sound either.
    way("film", 2.9, Say::ShowOver, 2.1, &[(2.10, -0.7)], &[]),
];

/// Called for one of its names, `None` if there is none.
fn find(name: &str) -> Option<usize> {
    WAYS.iter().position(|w| w.name == name)
}

pub struct Hello {
    why: Why,
    way: Option<usize>,
    /// Not a word this time; what it says along, if it does; not a sound either.
    mute: bool,
    says: Option<Say>,
    still: bool,
    /// What today is, if it is a day to remember.
    feast: Option<Feast>,
    /// Which wing waves, which way it looks: 1 the right side of the picture, -1 the left.
    side: f32,
    /// The side it was turned to in its nap; 0: it was not having one.
    nap: f32,
    /// Coming late: its legs, how far it is from its place, since when it brakes and how it stood then.
    legs: Walk,
    x: f32,
    brakes: Option<(f32, Pose)>,
    /// Seconds since it was cut short.
    cut: f32,
}

/// Comes from so far away (duck units), and runs past its place by so much.
const FAR: f32 = 1.75;
const PAST: f32 = 0.46;

/// Some things take turns from day to day, for the shuffled bags are new every morning: which of `n` it is now. `sort`:
/// its place in the number that is kept (`Memory::hellos`: six for each of them, and above that the way it did it last).
const SORTS: u32 = 5;
fn turn(c: &mut Ctx, sort: u32, n: u32) -> usize {
    let place = 6u32.pow(sort);
    let k = c.memory.hellos / place % 6;
    c.memory.hellos = c.memory.hellos - k * place + (k + 1) % 6 * place;
    (k % n) as usize
}
/// The first of these ways, from `k` on, that is not the one it did last, whatever that was for.
fn other(c: &mut Ctx, names: &[&str], k: usize) -> usize {
    let place = 6u32.pow(SORTS);
    let last = (c.memory.hellos / place) as usize;
    let ways = (0..names.len()).filter_map(|i| find(names[(k + i) % names.len()]));
    let way = ways.clone().find(|w| w + 1 != last).or(ways.clone().next()).unwrap_or(0);
    c.memory.hellos = c.memory.hellos % place + (way as u32 + 1) * place;
    way
}

impl Hello {
    fn with(why: Why) -> Self {
        Hello { why, way: None, mute: false, says: None, still: false, feast: None, side: 1.0, nap: 0.0, legs: Walk::with(vec2(0.0, 0.0), RUN), x: 0.0, brakes: None, cut: 0.0 }
    }
    /// The program has just been started.
    pub fn new() -> Self {
        Hello::with(Why::Start)
    }
    /// Called back from hiding (0), or somebody is back at the computer after so many seconds.
    pub fn again(absent: f32) -> Self {
        Hello::with(if absent > 0.0 { Why::Back(absent) } else { Why::Shown })
    }
    /// A film or a talk in full screen is over.
    pub fn show_over() -> Self {
        Hello::with(Why::Film)
    }
    /// They are here already, and nobody has told them yet what day it is.
    pub fn great_day() -> Self {
        Hello::with(Why::Great)
    }
    /// Without words, if it has said something only just now.
    pub fn mute(mut self, yes: bool) -> Self {
        self.mute = yes;
        self
    }
    /// One of its ways, for looking at it: "hop"; "hop+30" on the thirtieth day; "hop+Spring" on a festival.
    pub fn by_name(name: &str) -> Option<Self> {
        let (name, day) = name.split_once('+').unwrap_or((name, ""));
        let k = find(name)?;
        let feast = if day.is_empty() { None } else { Some(Feast::by_name(day)?) };
        Some(Hello { feast, ..Hello::with(Why::Way(k)) })
    }
    pub fn names() -> impl Iterator<Item = &'static str> {
        WAYS.iter().map(|w| w.name)
    }

    fn choose(&mut self, c: &mut Ctx) -> usize {
        self.side = c.rng.sign();
        self.nap = if c.was.yaw.abs() > 1.5 { c.was.yaw.signum() } else { 0.0 };
        // Is there room to come running?
        let free = |s: f32| (if s > 0.0 { c.area.x + c.area.w - c.spot.x } else { c.spot.x - c.area.x }) / c.unit;
        let wide = |s: f32| free(-s) > FAR + 0.9 && free(s) > PAST + 0.9;
        if !wide(self.side) {
            self.side = -self.side;
        }
        // (Nor may a calendar stand in its way. And nobody runs about while they write.)
        let wide = wide(self.side) && !year::due(c.now, c.memory) && !c.world.typing;
        // The first hello of the day, whatever brings it about.
        let first = c.memory.greeted != mood::today(c.now);
        if !matches!(self.why, Why::Way(_)) {
            self.feast = Feast::today(c.now, c.memory);
        }
        // On the first of January the page of last year may still be hanging there: that comes next, and says enough.
        let late = year::late(c.now, c.memory);
        if self.feast.is_none() && !late {
            c.memory.greeted = mood::today(c.now);
        }
        let (morning, day) = (matches!(c.now.hour, 5..=10), matches!(c.now.hour, 5..=17));
        const HOUR: f32 = 3600.0;
        let (names, k, say): (&[&str], usize, Say) = match self.why {
            Why::Way(k) => (&[WAYS[k].name], 0, WAYS[k].say),
            Why::Film => (&["film", "eye"], 0, Say::ShowOver),
            Why::Shown => (&["pop", "wrong", "tiny"], turn(c, 1, 3), Say::Unhide),
            Why::Back(s) if s as f64 > DAY => (&["long", "jump"], 0, Say::LongTimeNoSee),
            // The longer they were away, the gladder it is.
            Why::Back(s) if s > 3.0 * HOUR => (&["jump", "stand"], 0, Say::Returned),
            Why::Back(s) if s > 0.5 * HOUR => (&["stand", "jump"], 0, Say::Returned),
            Why::Back(_) => (&["eye", "stand"], 0, Say::Returned),
            Why::Great => (&["jump", "stand"], 0, Say::Returned),
            Why::Start if c.off > DAY => (&["long", "late"], 0, Say::LongTimeNoSee),
            Why::Start if morning && first => (&["drowsy", "stretch"], turn(c, 2, 2), Say::HelloMorning),
            Why::Start if day => (&["late", "behind", "hop"], turn(c, 3, 3), Say::Hello),
            Why::Start => (&["settle", "yawn"], turn(c, 4, 2), Say::HelloEvening),
        };
        // Nobody has asked for it when somebody comes back or a film is over.
        self.still = matches!(self.why, Why::Back(_) | Why::Film | Why::Great);
        let speaks = turn(c, 0, 3) == 0 || matches!(say, Say::LongTimeNoSee);
        self.says = Some(say).filter(|_| speaks && !self.mute && !late);
        let names: Vec<&str> = names.iter().map(|n| if *n == "late" && !wide { "hop" } else { *n }).collect();
        other(c, &names, k)
    }

    /// Runs in, brakes too late with its heels in the ground, and tiptoes back as if nothing had happened.
    fn late(&mut self, c: &mut Ctx) {
        let (t, s) = (c.t, self.side);
        if self.x == 0.0 && self.brakes.is_none() {
            self.x = -FAR * s;
            c.walk.x += self.x;
            self.legs = Walk::with(vec2(9.0 * s, 0.0), RUN);
        }
        let Some((since, last)) = self.brakes else {
            // It is at full speed already; and whoever begins to write now does not leave it standing half the way.
            let (went, typing) = (c.walk.x, std::mem::take(&mut c.world.typing));
            c.t = t + 0.7;
            self.legs.step(c);
            (c.t, c.world.typing) = (t, typing);
            self.x += c.walk.x - went;
            mien::HAPPY.put(c.pose);
            c.pose.size = back_out(part(0.0, 0.22, t));
            if self.x * s > -0.15 {
                self.brakes = Some((t, *c.pose));
            }
            return;
        };
        let (u, dt) = (t - since, c.dt);
        let now = |at: f32| u >= at && u - dt < at;
        for at in [0.04, 0.16, 0.30] {
            if now(at) {
                c.fx.pop(Bit::Puff, vec2(look::ANKLE.x * s, 0.06), c.rng);
            }
        }
        if now(0.05) {
            c.sound(Sound::Slide, 1.0, 0.35);
        }
        if now(0.56) {
            // The feet stand; the belly does not.
            c.soft.kick(Node::Belly, vec3(s * 2.6, -0.8, 1.2));
            c.soft.kick(Node::Tuft, vec3(s * 2.5, 0.0, 0.0));
            c.soft.bounce(-1.7);
        }
        // Slides on, slower and slower; later four quick little steps back.
        let back = smooth(1.45, 2.15, u);
        let x = s * (-0.15 + (PAST + 0.15) * (1.0 - (1.0 - part(0.0, 0.58, u)).powf(2.1)) - PAST * back);
        c.walk.x += x - self.x;
        self.x = x;
        let mut p = Pose::default();
        let slide = hold(u, 0.62, 0.08, 0.10);
        let tip = k!(u; 0.50 0, 0.66 1, 0.84 -0.35, 1.02 0);
        p.yaw = s * k!(u; 0 0.98, 0.95 0.98, 1.25 0);
        p.lean.x = 0.34 * slide - 0.30 * tip;
        p.head = vec3(-0.20 * slide + 0.22 * tip, s * k!(u; 0.80 0, 1.0 -0.45, 1.25 0), 0.0);
        for f in &mut p.foot {
            f.at.z = 0.24 * slide;
            f.pitch = 0.60 * slide;
        }
        wings(&mut p, 1.25 * slide + 1.0 * tip.max(0.0) + 0.42 * hold(u - 1.3, 0.95, 0.15, 0.2), -0.55 * slide + 0.8 * tip.max(0.0));
        let gone = hold(u - 1.45, 0.72, 0.05, 0.08);
        let a = (u - 1.45) * 2.9 * TAU;
        for (f, w) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at.y += 0.075 * gone * (w * a.sin()).max(0.0);
        }
        p.lean.z = 0.05 * gone * a.sin();
        p.squash = 1.0 + 0.05 * gone + 0.03 * k!(u; 2.2 0, 2.4 1, 3 0);
        // Did anybody see that?
        let shy = if s > 0.0 { mien::SHY } else { mien::SHY.flip() };
        wear(&mut p, u, mien::HAPPY, &[(0.0, 0.08, mien::STARTLED), (0.90, 0.25, shy), (2.15, 0.15, mien::LAUGH), (2.55, 0.15, mien::HAPPY), (3.0, 0.2, mien::SMILE)]);
        wave(&mut p, u - 2.15, 1.05, (s > 0.0) as usize);
        p.tail.x = wig(u, 6.0, 2.3, 2.8);
        p.curious = smooth(2.9, 3.2, u);
        *c.pose = last.mix(&p, smooth(0.0, 0.09, u));
    }

    fn act(&mut self, name: &str, c: &mut Ctx) {
        let (t, s) = (c.t, self.side);
        let i = (s < 0.0) as usize;
        if name == "late" {
            return self.late(c);
        }
        // What flies around, never before its face.
        const EAR: f32 = look::EYE[1] + 0.5;
        for &(at, bit, x, y) in match name {
            "long" => &[(2.1, Bit::Heart, 0.5, EAR), (2.6, Bit::Heart, -0.5, EAR), (3.1, Bit::Heart, 0.3, TOP - 0.1)][..],
            "jump" => &[(2.0, Bit::Heart, BESIDE, EAR), (2.5, Bit::Heart, -BESIDE, EAR)],
            "pop" | "wrong" => &[(0.2, Bit::Star, BESIDE, 1.3), (0.2, Bit::Star, -BESIDE, 1.3), (0.24, Bit::Star, BESIDE, 0.8), (0.24, Bit::Star, -BESIDE, 0.8)],
            "tiny" => &[(1.9, Bit::Star, BESIDE, 1.3), (1.9, Bit::Star, -BESIDE, 1.3), (1.94, Bit::Star, 0.0, TOP + 0.1)],
            _ => &[],
        } {
            if c.at(at) {
                c.fx.pop(bit, vec2(x * s, y), c.rng);
            }
        }
        if name == "drowsy" {
            // Slept on it: the curl is bent, until it springs up.
            let k = Node::Tuft as usize;
            if t < 1.85 {
                c.soft.lean[k] = vec3(-0.17 * s, -0.06, 0.0);
            } else if c.at(1.85) {
                c.soft.nodes[k].x += std::mem::take(&mut c.soft.lean[k]);
            }
        }
        let left_eye = c.hand.pointer.is_some_and(|q| q.x < c.spot.x) as usize;
        let there = toward(c).unwrap_or(vec2(0.7 * s, 0.1));
        let p = &mut *c.pose;
        p.curious = 0.0;
        face(name, p, t, s);
        match name {
            "drowsy" => {
                // Nods off on its feet, starts, shakes the sleep out: there you are!
                let nod = k!(t; 0 0.35, 0.50 0.8, 0.72 1.3, 0.80 -0.5, 0.98 0, 1.25 0.5, 1.55 0.3, 1.7 0);
                let z = k!(t; 0 1, 0.72 1, 0.79 0, 1.0 0, 1.22 0.95, 1.55 0.8, 1.7 0);
                p.head = vec3(-0.28 * nod, 0.0, -0.16 * s * z);
                p.lean = vec3(-0.06 * nod, 0.0, 0.06 * s * osc(t, 0.45) * z);
                p.squash = k!(t; 0 0.95, 0.72 0.94, 0.80 1.06, 1.0 1, 1.3 0.97, 1.7 0.94, 2.2 1.05, 2.4 1);
                shake(p, t - 1.66, 0.52);
                wave(p, t - 2.35, 1.3, i);
            }
            "stretch" => {
                // As long as it can be, on its toes, down to the last shiver; then it sees who is there.
                let made = (p.face, p.beak);
                gesture::pose("wingsup", p, t * 1.02, s);
                (p.face, p.beak) = made;
                for w in &mut p.wing {
                    w.raise = w.raise.min(UP);
                }
                p.head.x = 0.10 * hold(t - 0.45, 1.25, 0.4, 0.3);
                p.tail.x = wig(t, 6.0, 1.75, 2.25);
                wave(p, t - 2.3, 1.3, i);
            }
            "behind" => {
                // Something over there is very interesting. Somebody behind it? Turns with a jump.
                let busy = hold(t, 0.72, 0.01, 0.10);
                let up = k!(t; 0.70 0, 0.80 1, 1.65 1, 1.85 0);
                let u = part(1.84, 2.20, t);
                p.yaw = 2.35 * s * (1.0 - smooth(0.05, 1.0, u));
                p.at.y = 0.26 * 4.0 * u * (1.0 - u);
                p.head = vec3(-0.42 * busy + 0.04 * osc(t, 7.0) * busy, -1.28 * s * k!(t; 0.98 0, 1.2 1, 1.8 1, 2.05 0), 0.10 * s * up);
                p.crane.y = 0.08 * up;
                p.lean.x = -0.16 * busy;
                p.tail = vec2(1.1 * osc(t, 3.4) * busy + wig(t, 6.0, 2.35, 2.9), 0.5 * busy + 0.3 * up);
                p.hips.x = 0.05 * osc(t, 3.4) * busy + 0.05 * wig(t, 6.0, 2.35, 2.9);
                p.squash = k!(t; 0.70 1, 0.80 1.06, 1.65 1.05, 1.82 0.84, 1.95 1.10, 2.16 1.02, 2.3 0.9, 2.5 1);
                wings(p, k!(t; 1.84 0, 2.0 1.4, 2.2 1.0, 2.7 0.9, 3.0 0) + 0.12 * osc(t, 5.0) * hold(t - 2.2, 0.7, 0.1, 0.2), 0.2);
            }
            "hop" => {
                let u = part(0.14, 0.48, t);
                p.at.y = 0.24 * 4.0 * u * (1.0 - u);
                p.squash = k!(t; 0 1, 0.13 0.84, 0.22 1.10, 0.44 1.03, 0.56 0.9, 0.75 1.02, 0.95 1);
                wings(p, k!(t; 0.10 -0.1, 0.24 1.4, 0.48 0.7, 0.70 0), 0.0);
                p.tail.x = wig(t, 6.0, 1.0, 1.7);
                p.hips.x = 0.045 * wig(t, 6.0, 1.0, 1.7);
                wave(p, t - 0.62, 1.7, i);
            }
            "settle" => {
                // One slow wave, then it sinks into itself, shuffles until it sits right, and shuts its eyes for a moment.
                let a = k!(t; 1.6 0, 1.72 -0.12, 2.1 1, 3.5 1, 3.85 0);
                let snug = wig(t, 3.4, 2.05, 2.75);
                p.squash = 1.0 - 0.085 * a;
                p.hips = vec3(0.03 * snug, -0.03 * a, 0.0);
                p.lean.z = -0.05 * snug;
                p.breath = k!(t; 1.9 0, 2.5 1, 2.9 1, 3.5 0);
                wings(p, 0.16 * a, 0.0);
                wave(p, (t - 0.12) * 0.72, 1.05, i);
                p.head.z += -0.13 * s * k!(t; 2.2 0, 2.7 1, 3.4 1, 3.8 0);
            }
            "yawn" => {
                // A small wave is all it can manage after that.
                let made = (p.face, p.beak);
                gesture::pose("yawn", p, t, s);
                (p.face, p.beak) = made;
                wave(p, (t - 2.2) * 0.85, 1.15, i);
                p.head.z += 0.10 * s * hold(t - 2.2, 1.6, 0.4, 0.4);
            }
            "long" => {
                // Bored. A glance; bored again. Wait: that was you! Then there is no holding it.
                let turn = k!(t; 0 1, 0.42 1, 0.55 0.1, 0.68 0.1, 0.82 1, 0.98 1, 1.09 -0.08, 1.2 0);
                let stiff = k!(t; 1.0 0, 1.10 1, 1.62 1, 1.74 0);
                p.head = vec3(0.04 * stiff, -0.60 * s * turn, 0.10 * s * turn);
                p.face.look = [-0.7 * s * turn, 0.0];
                let go = hold(t - 1.78, 1.92, 0.12, 0.22);
                let a = (t - 1.78) * 2.7 * TAU;
                for (f, w) in p.foot.iter_mut().zip([1.0, -1.0]) {
                    f.at.y = 0.15 * go * (w * a.sin()).max(0.0);
                    f.pitch = -0.5 * go * (w * a.sin()).max(0.0);
                }
                p.at.y = 0.06 * go * a.sin().abs();
                p.lean.z = 0.11 * go * a.sin();
                p.hips.x = -0.04 * go * a.sin();
                p.head.z += -0.13 * go * (a - 0.5).sin();
                p.head.x += 0.10 * go;
                p.crane.y = 0.09 * stiff + 0.03 * go;
                p.squash = 1.0 + 0.07 * stiff - 0.12 * bump(part(1.62, 1.82, t)) + 0.03 * go * (2.0 * a).cos();
                wings(p, 0.40 * stiff + go * (1.0 + 0.5 * (2.0 * a).cos()), 0.0);
                p.tail.x = go * osc(t, 6.0) + wig(t, 6.0, 3.6, 3.95);
            }
            "pop" => {
                burst(p, t);
                wings(p, k!(t; 0.12 1.6, 0.42 1.4, 0.55 1.0, 1.35 1.0, 1.7 0) + 0.16 * osc(t, 4.0) * hold(t - 0.6, 0.8, 0.1, 0.2), 0.0);
                p.tail.x = wig(t, 6.0, 1.2, 1.8);
                p.hips.x = 0.045 * wig(t, 6.0, 1.2, 1.8);
                p.head.z = 0.14 * s * k!(t; 0.55 0, 0.8 1, 1.5 1, 1.9 0);
            }
            "wrong" => {
                // Here I am! Where are you? Oh.
                burst(p, t);
                let u = part(1.78, 2.10, t);
                let seek = k!(t; 0.60 0, 0.80 0.8, 1.05 0.8, 1.30 -1, 1.72 -1, 1.95 0);
                p.yaw = (2.9 * s + 0.40 * s * seek) * (1.0 - smooth(0.05, 1.0, u));
                p.at.y += 0.20 * 4.0 * u * (1.0 - u);
                p.head = vec3(0.0, 0.62 * s * seek, 0.10 * s * seek);
                if t < 2.2 {
                    p.face.look = [0.6 * s * seek, 0.0];
                }
                p.squash *= k!(t; 1.62 1, 1.76 0.85, 1.9 1.08, 2.08 1.02, 2.2 0.92, 2.4 1);
                wings(p, k!(t; 0.12 1.6, 0.45 1.2, 0.95 1.1, 1.35 0.3, 1.8 0.2, 1.95 0.9, 2.2 0.1), 0.0);
                // A shrug, and red cheeks.
                let shrug = k!(t; 2.40 0, 2.56 1, 2.68 0.6, 2.8 1, 3.1 0);
                wings(p, p.wing[0].raise + 0.45 * shrug, -0.25 * shrug);
                p.head.z += 0.14 * s * k!(t; 2.35 0, 2.6 1, 3.0 1, 3.25 0);
                p.tail.x = 0.45 * wig(t, 5.0, 0.5, 1.2);
            }
            "tiny" => {
                // The rest of it comes in two puffs.
                p.size = k!(t; 0.10 0, 0.22 0.40, 0.32 0.34, 1.50 0.34, 1.60 0.66, 1.70 0.60, 1.84 0.60, 1.96 1.10, 2.10 0.97, 2.22 1);
                p.squash = k!(t; 0.10 1.3, 0.32 0.85, 0.45 1, 1.38 1, 1.50 0.86, 1.60 1.12, 1.72 0.94, 1.84 0.90, 1.96 1.16, 2.12 0.9, 2.3 1.02, 2.45 1);
                p.breath = k!(t; 1.3 0, 1.5 1, 1.6 0.2, 1.82 1, 1.96 0);
                let seek = k!(t; 0.42 0, 0.55 1, 0.72 1, 0.86 -1, 1.05 -1, 1.2 0);
                p.head = vec3(0.24 * k!(t; 1.1 0, 1.25 1, 1.45 1, 1.6 0), 0.7 * s * seek, 0.0);
                p.face.look = [0.7 * s * seek, 0.0];
                wings(p, 0.5 * bump(part(1.44, 1.80, t)) + k!(t; 1.8 0, 1.96 1.5, 2.15 1.0, 2.55 1.0, 2.85 0), 0.0);
                p.tail.x = wig(t, 6.0, 2.2, 2.8);
            }
            "eye" | "stand" | "jump" => {
                let len = 1.42;
                if self.nap != 0.0 {
                    // Out of its nap the way it went in.
                    gesture::pose("nap", p, 5.2 + 2.0 * smooth(0.0, 1.0, part(0.0, len, t)).max(t / len).min(1.0), self.nap);
                } else {
                    // First one eye, then the other.
                    let sat = k!(t; 0 1, 0.9 1, 1.25 -0.2, 1.45 0);
                    p.squash = 1.0 - 0.06 * sat;
                    p.head.x = -0.10 * sat;
                    let open = [k!(t; 0.40 0, 0.50 1), k!(t; 0.95 0, 1.05 1, 1.18 1, 1.24 0, 1.30 1)];
                    for (n, z) in [(left_eye, open[0]), (1 - left_eye, open[1])] {
                        p.face.eye[n] = mien::ASLEEP.face.eye[n].mix(p.face.eye[n], z);
                    }
                    // One eye is enough to find out who it is.
                    let seek = k!(t; 0.56 0, 0.64 1, 1.25 1, 1.45 0);
                    gaze(p, there * seek, there * 0.7 * k!(t; 0.62 0, 0.80 1, 1.3 1, 1.55 0));
                }
                p.curious = 0.0;
                match name {
                    "eye" => {
                        wave(p, t - 1.45, 1.15, i);
                    }
                    "stand" => {
                        let up = k!(t; 1.45 0, 1.55 -0.1, 1.90 1, 2.15 1, 2.35 0);
                        wings(p, 1.5 * up + 0.03 * osc(t, 10.0) * hold(t - 1.9, 0.3, 0.05, 0.1), 0.0);
                        p.squash *= k!(t; 1.45 1, 1.55 0.95, 1.90 1.09, 2.15 1.09, 2.34 0.95, 2.5 1);
                        p.tail.x = wig(t, 6.0, 2.9, 3.5);
                        p.hips.x += 0.045 * wig(t, 6.0, 2.9, 3.5);
                        wave(p, t - 2.45, 1.25, i);
                    }
                    _ => {
                        for (a, h) in [(1.58, 0.26), (2.06, 0.34)] {
                            let u = part(a, a + 0.36, t);
                            p.at.y += h * 4.0 * u * (1.0 - u);
                        }
                        p.squash *= k!(t; 1.44 1, 1.57 0.84, 1.68 1.10, 1.90 1.02, 2.02 0.82, 2.14 1.12, 2.38 1.02, 2.5 0.9, 2.7 1);
                        wings(p, k!(t; 1.55 0, 1.70 1.5, 1.92 0.8, 2.04 0.5, 2.20 1.6, 2.42 0.9, 2.75 0) + p.wing[0].raise, 0.0);
                        p.tail.x = osc(t, 6.0) * hold(t - 2.5, 1.3, 0.1, 0.4);
                        p.hips.x += 0.05 * osc(t, 6.0) * hold(t - 2.5, 1.3, 0.1, 0.4);
                        wave(p, t - 2.6, 1.2, i);
                    }
                }
            }
            _ => {
                // Is it over? A long neck, one look to each side; all is well.
                let up = k!(t; 0.12 0, 0.32 1, 1.72 1, 2.05 0);
                let seek = k!(t; 0.38 0, 0.55 1, 0.95 1, 1.22 -1, 1.60 -1, 1.85 0);
                p.crane.y = 0.10 * up;
                p.squash = 1.0 + 0.06 * up - 0.05 * bump(part(2.0, 2.45, t));
                p.head = vec3(0.05 * up, 0.62 * s * seek, 0.10 * s * k!(t; 0.44 0, 0.62 1, 1.0 1, 1.28 -1, 1.66 -1, 1.92 0));
                p.face.look = [0.7 * s * seek, 0.1 * up];
                wings(p, 0.20 * bump(part(2.0, 2.5, t)), 0.0);
                p.tail.x = wig(t, 6.0, 2.2, 2.75);
                p.hips.x = 0.045 * wig(t, 6.0, 2.2, 2.75);
                p.breath = k!(t; 0.2 0, 0.5 0.8, 1.8 0.8, 2.1 0);
            }
        }
        let over = WAYS[self.way.unwrap_or(0)].len;
        p.curious = smooth(over - 0.4, over, t);
    }
}

/// The faces it makes, one after the other.
fn face(name: &str, p: &mut Pose, t: f32, s: f32) {
    use mien::*;
    match name {
        "drowsy" => wear(p, t, SLEEPY, &[(0.46, 0.20, ASLEEP), (0.74, 0.07, SURPRISED), (1.02, 0.22, SLEEPY), (1.62, 0.08, TICKLED), (2.16, 0.12, SMILE), (2.42, 0.14, HAPPY), (3.25, 0.3, SMILE)]),
        "stretch" => wear(p, t, CALM, &[(0.35, 0.25, TICKLED), (1.62, 0.18, CURIOUS), (2.35, 0.14, HAPPY), (3.1, 0.3, SMILE)]),
        "behind" => wear(p, t, CURIOUS, &[(1.15, 0.09, SURPRISED), (1.84, 0.12, LAUGH), (2.70, 0.14, HAPPY), (3.0, 0.3, SMILE)]),
        "hop" => wear(p, t, SMILE, &[(0.06, 0.12, LAUGH), (0.95, 0.14, HAPPY), (2.1, 0.3, SMILE)]),
        "settle" => wear(p, t, SMILE, &[(0.15, 0.15, HAPPY), (1.45, 0.25, SMILE), (2.38, 0.16, SLEEPY), (2.60, 0.14, ASLEEP), (3.10, 0.12, SLEEPY), (3.24, 0.16, SMILE)]),
        "yawn" if t < 2.0 => yawn(part(0.1, 1.95, t)).put(p),
        "yawn" => wear(p, t, yawn(1.0), &[(2.0, 0.2, SLEEPY), (3.2, 0.3, SMILE)]),
        "long" => {
            wear(p, t, SPEECHLESS, &[(0.98, 0.10, SURPRISED), (1.66, 0.12, laughing(t)), (2.55, 0.14, LOVE), (3.6, 0.2, SMILE)]);
        }
        "pop" => wear(p, t, TICKLED, &[(0.40, 0.12, LAUGH), (0.95, 0.14, HAPPY), (1.8, 0.3, SMILE)]),
        "wrong" => {
            let shy = if s > 0.0 { SHY } else { SHY.flip() };
            wear(p, t, HAPPY, &[(0.60, 0.15, CURIOUS), (1.38, 0.08, SURPRISED), (2.32, 0.14, shy), (2.85, 0.14, LAUGH), (3.05, 0.2, SMILE)]);
        }
        "tiny" => {
            // Twice it holds its breath and blows itself up.
            let blown = Mien { cheek: [1.0; 2], beak: 0.0, ..TICKLED };
            wear(p, t, SURPRISED, &[(0.44, 0.12, CURIOUS), (1.22, 0.14, blown), (1.52, 0.06, SURPRISED), (1.68, 0.08, blown), (1.88, 0.08, LAUGH), (2.35, 0.14, HAPPY), (2.7, 0.2, SMILE)]);
        }
        "eye" => wear(p, t, CURIOUS, &[(1.45, 0.14, HAPPY), (2.4, 0.3, SMILE)]),
        "stand" => wear(p, t, CURIOUS, &[(1.50, 0.14, LAUGH), (2.36, 0.14, HAPPY), (3.3, 0.3, SMILE)]),
        "jump" => wear(p, t, CURIOUS, &[(1.44, 0.14, LAUGH), (2.60, 0.14, LOVE), (3.5, 0.2, SMILE)]),
        _ => wear(p, t, CALM, &[(0.30, 0.15, CURIOUS), (1.9, 0.2, SMILE)]),
    }
}

/// Out of nothing: up from a dot, a little too big, and down on its feet.
fn burst(p: &mut Pose, t: f32) {
    let u = part(0.10, 0.42, t);
    p.size = k!(t; 0.10 0, 0.26 1.10, 0.40 0.98, 0.52 1);
    p.squash = k!(t; 0.10 1.35, 0.26 1.14, 0.40 1.02, 0.50 0.84, 0.68 1.05, 0.85 1);
    p.at.y = 0.30 * 4.0 * u * (1.0 - u);
}

impl Act for Hello {
    fn name(&self) -> &'static str {
        "hello"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    /// High enough to be pulled up by its tuft while it jumps.
    fn room(&self) -> Room {
        Room { left: 1.9, right: 1.9, up: 3.7, down: 0.45 }
    }
    /// Words hang above the flower, too.
    fn crown(&self, p: &Pose) -> f32 {
        TOP + p.at.y + self.feast.as_ref().map_or(0.0, Feast::tall)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if let Some(f) = &self.feast {
            f.draw(rig, &cam.worn());
        }
    }
    /// Pinched in the middle of a jump, it needs the sky over it until it has come down; and the flower shuts.
    fn pack(&mut self, dt: f32) -> bool {
        self.cut += dt;
        if let Some(f) = &mut self.feast {
            f.shut(dt);
        }
        self.cut < 0.35
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let way = match self.way {
            Some(w) => w,
            None => self.choose(c),
        };
        self.way = Some(way);
        let w = &WAYS[way];
        if c.at(w.at) {
            match &mut self.feast {
                // If nobody can listen now, the next hello speaks of it.
                Some(f) if !(self.mute || c.world.typing || c.world.hush) => f.begin(c),
                None if may_talk(c) => {
                    if let Some(s) = self.says {
                        c.tell(s);
                    }
                }
                _ => {}
            }
        }
        for &(at, v) in w.shoves {
            if c.at(at) {
                c.soft.bounce(v);
                c.soft.kick(Node::Belly, vec3(0.0, 0.5 * v, 0.0));
            }
        }
        for &(at, sound, pitch, gain) in w.sounds {
            if c.at(at) && !self.still {
                c.sound(sound, pitch, gain);
            }
        }
        self.act(w.name, c);
        if let Some(f) = &mut self.feast {
            f.step(c);
        }
        if c.t < w.len || self.feast.as_ref().is_some_and(Feast::lively) { Flow::Stay } else { Flow::Done }
    }
}
