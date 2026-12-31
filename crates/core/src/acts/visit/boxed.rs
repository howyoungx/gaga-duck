//! Neighbours, and all that we do not know: they come in a box. What is in there? It has a look; and it knocks.
use super::guest::*;
use super::Visit;
use crate::acts::keys::{k, osc};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::grow::Stage;
use crate::mien;
use crate::props::crate_box::Words;
use crate::props::parcel::Parcel;
use crate::synth::Sound;
use crate::town::card::Card;
use crate::util::{bump, hold};
use glam::{vec2, vec3};

/// Three of them live next door. They have a name, a door, a mind, and a word on their box.
struct Neighbour {
    name: [u16; 2],
    temper: u8,
    words: Words,
    tone: u32,
}
const NEIGHBOURS: [Neighbour; 3] = [
    Neighbour { name: [2, 1], temper: 3, words: Words(&["不是快递"], 0.27, false), tone: 0xF29A3B },
    Neighbour { name: [1, 3], temper: 6, words: Words(&["易碎", "它自己说的"], 0.225, false), tone: 0x7FB2D9 },
    Neighbour { name: [3, 2], temper: 0, words: Words(&["此面朝上"], 0.27, true), tone: 0xE8909C },
];
/// All others.
const STRANGE: Words = Words(&["没有人"], 0.32, false);
pub(super) const MANY: u32 = NEIGHBOURS.len() as u32;

/// The one who lives at door 1 to `MANY`. (No real plate has one of these numbers: there are 887 million.)
pub(super) fn neighbour(door: u32) -> Card {
    let n = &NEIGHBOURS[(door.max(1) - 1) as usize % NEIGHBOURS.len()];
    Card { species: 0, name: n.name, wear: 0, stage: Stage::Grown, temper: n.temper, can: 0, door, visit: 0 }
}
pub(super) fn lives_here(c: &Card) -> bool {
    c.visit == 0 && (1..=MANY).contains(&c.door)
}
pub(super) fn parcel(c: &Card) -> Parcel {
    match NEIGHBOURS.get(c.door.wrapping_sub(1) as usize).filter(|_| lives_here(c)) {
        Some(n) => Parcel::new(c.species, n.words, n.tone),
        None => Parcel::new(c.species, STRANGE, 0),
    }
}

impl Visit {
    /// There, on tiptoe; and later home again. So far it goes.
    #[optimize(size)]
    fn beside(&self, d: &mut Duo, t: f32, comes: f32, goes: f32) -> f32 {
        let near = (self.apart - 1.16).max(0.0);
        let there = smooth(comes, comes + 0.8, t) * (1.0 - smooth(goes, goes + 0.7, t));
        let walks = bump(part(comes, comes + 0.8, t)) + bump(part(goes, goes + 0.7, t));
        waddles(&mut d.h, near * there * 1.4, walks.min(1.0));
        d.h.at.x += near * there;
        d.h.yaw = 0.5 + 0.28 * there;
        there
    }
    /// "Bang." The box jumps.
    fn jolt(d: &mut Duo, t: f32) {
        d.g.at.y += 0.07 * bump(part(0.0, 0.16, t));
        d.g.roll += 0.07 * (-9.0 * t.max(0.0)).exp() * osc(t, 5.0) * (t > 0.0) as u8 as f32;
    }

    /// It only wants to know whether there is anybody in there.
    #[optimize(size)]
    pub(super) fn peek(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const LIFTS: f32 = 1.75;
        const SEES: f32 = 2.75;
        const SHUTS: f32 = 5.0;
        const BITES: f32 = 8.0;
        let there = self.beside(d, t, 0.5, 5.9);
        face(&mut d.h, &mien::CURIOUS, 0.7, 0.1, smooth(0.0, 0.3, t));
        // As long as it can make itself; and up goes the lid.
        let tall = smooth(1.3, 1.7, t) * (1.0 - smooth(SHUTS + 0.45, SHUTS + 0.8, t));
        d.h.squash *= 1.0 + 0.13 * tall;
        d.h.at.y += 0.05 * tall;
        d.h.foot.iter_mut().for_each(|f| f.pitch -= 0.30 * tall);
        let lid = smooth(LIFTS, LIFTS + 0.45, t) * (1.0 - smooth(SHUTS, SHUTS + 0.55, t));
        d.h.wing[0].raise += 1.45 * tall;
        d.h.wing[0].swing += 0.7 * tall;
        d.b.flaps = [0.12 + 0.35 * lid, 0.12 + 2.0 * lid];
        d.h.lean.z -= 0.16 * tall;
        d.h.head += vec3(-0.12, 0.25, -0.12) * tall;
        face(&mut d.h, &mien::CURIOUS, 0.9, -0.55, tall);
        // Somebody looks back.
        let up = smooth(SEES - 0.15, SEES + 0.25, t) * (1.0 - smooth(SHUTS - 0.35, SHUTS + 0.05, t));
        d.b.head = up;
        d.g.face.look = [-0.9 * up - 0.3 * (1.0 - up), 0.35 * up];
        let wide = hold(t - SEES - 0.12, SHUTS - SEES - 0.1, 0.05, 0.25);
        face(&mut d.h, &mien::STARTLED, 0.95, 0.05, wide);
        d.h.beak *= 1.0 - wide;
        d.h.lean.z += 0.10 * wide;
        d.h.tuft.x -= 0.5 * wide;
        // One blinks, the other one blinks.
        let blink = |at: f32| hold(t - at, 0.17, 0.05, 0.06);
        let (a, b) = ((blink(3.65) + blink(4.30)).min(1.0), blink(3.98));
        for i in 0..2 {
            d.g.face.eye[i].upper *= 1.0 - a;
            d.g.face.eye[i].lower *= 1.0 - a;
            d.h.face.eye[i] = d.h.face.eye[i].mix(d.h.face.eye[i].shut(), b);
        }
        // It has seen nothing at all.
        let calm = smooth(SHUTS + 0.1, SHUTS + 0.4, t);
        face(&mut d.h, &mien::SPEECHLESS, 0.0, 0.0, calm);
        // And there was nothing to be heard.
        for at in [BITES, BITES + 0.42] {
            Visit::jolt(d, t - at);
            if self.now(at + 0.02) {
                for x in [-0.10, 0.02, 0.12] {
                    c.fx.pop(Bit::Crumb(0xF7C948), vec2(self.side * (self.apart + x), 1.32), c.rng);
                }
            }
        }
        let hears = hold(t - BITES - 0.10, 1.1, 0.05, 0.2);
        face(&mut d.h, &mien::STARTLED, 1.0, 0.1, hears);
        d.h.beak *= 1.0 - hears;
        d.h.squash *= 1.0 + 0.05 * hears;
        let after = smooth(BITES + 1.25, BITES + 1.45, t);
        face(&mut d.h, &mien::SMUG, -0.8, 0.8, after);
        face(&mut d.g, &mien::CALM, 0.7, 0.4, after);
        c.score(t - self.dt, t, &[
            (0.65, Sound::Step, 1.3, 0.2), (0.95, Sound::Step, 1.4, 0.2), (LIFTS + 0.05, Sound::Rustle, 1.0, 0.5), (SEES + 0.05, Sound::Pop, 0.7, 0.5), (SHUTS + 0.5, Sound::Tick, 0.7, 0.5),
            (3.65, Sound::Tick, 1.8, 0.2), (3.98, Sound::Tick, 1.5, 0.2), (4.30, Sound::Tick, 1.8, 0.2), (BITES, Sound::Crunch, 0.9, 0.8), (BITES + 0.42, Sound::Crunch, 0.8, 0.8), (BITES + 0.85, Sound::Gulp, 0.9, 0.5),
        ]);
        let _ = there;
        if self.now(6.75) {
            self.says(c, false, "visit.empty");
        }
        t > BITES + 2.2
    }

    /// It knocks once. Somebody knocks twice.
    #[optimize(size)]
    pub(super) fn inside(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const KNOCKS: f32 = 1.55;
        const BACK: [f32; 2] = [2.25, 2.50];
        const LIFTS: f32 = 3.5;
        const SINKS: f32 = 6.7;
        self.beside(d, t, 0.4, 7.7);
        face(&mut d.h, &mien::CURIOUS, 0.8, 0.0, smooth(0.0, 0.3, t));
        let knock = hold(t - KNOCKS + 0.20, 0.34, 0.16, 0.12);
        d.h.wing[0].raise += 1.0 * knock;
        d.h.wing[0].swing += 1.2 * knock;
        d.h.lean.z -= 0.10 * knock;
        for at in BACK {
            Visit::jolt(d, t - at);
        }
        let odd = hold(t - BACK[0], 1.0, 0.06, 0.2);
        face(&mut d.h, &mien::SURPRISED, 0.8, -0.1, odd);
        d.h.head.z += 0.30 * smooth(2.7, 2.9, t) * (1.0 - smooth(LIFTS - 0.2, LIFTS, t));
        // Off with the lid. A box. Off with its lid. A box.
        let open = smooth(LIFTS, LIFTS + 0.35, t) * (1.0 - smooth(SINKS + 0.25, SINKS + 0.6, t));
        d.b.flaps = [0.12 + 2.0 * open; 2];
        d.h.wing[0].raise += 1.3 * hold(t - LIFTS + 0.15, 0.65, 0.15, 0.2) + 1.3 * hold(t - SINKS, 0.75, 0.2, 0.2);
        d.b.inner = k!(t; 3.75 0, 4.25 1.08, 4.4 1.0) * (1.0 - smooth(SINKS, SINKS + 0.4, t));
        d.b.least = k!(t; 5.1 0, 5.35 1.1, 5.45 1.0) * (1.0 - smooth(SINKS - 0.35, SINKS - 0.05, t));
        face(&mut d.h, &mien::SURPRISED, 0.8, 0.45, smooth(LIFTS + 0.4, LIFTS + 0.6, t));
        d.h.head.x += 0.16 * smooth(4.0, 4.3, t) * (1.0 - smooth(6.0, 6.2, t));
        // (That is what people are for: to be looked at.)
        face(&mut d.h, &mien::SPEECHLESS, -0.25, 0.0, smooth(5.85, 6.0, t));
        d.h.yaw -= 0.5 * smooth(5.8, 6.1, t) * (1.0 - smooth(SINKS - 0.1, SINKS + 0.1, t));
        d.g.face.look = [-0.8, 0.1];
        if self.now(KNOCKS) {
            self.shaken = 0.0;
        }
        c.score(t - self.dt, t, &[
            (0.6, Sound::Step, 1.2, 0.2), (0.95, Sound::Step, 1.3, 0.2), (KNOCKS, Sound::Thud, 1.5, 0.7), (BACK[0], Sound::Thud, 1.1, 0.7), (BACK[1], Sound::Thud, 1.1, 0.7),
            (LIFTS, Sound::Rustle, 1.0, 0.5), (3.85, Sound::Pop, 0.8, 0.6), (5.15, Sound::Pop, 1.5, 0.5), (SINKS - 0.3, Sound::Plop, 1.4, 0.3), (SINKS + 0.1, Sound::Plop, 1.0, 0.3), (SINKS + 0.55, Sound::Tick, 0.7, 0.5),
        ]);
        if self.now(8.35) {
            self.says(c, false, "visit.inside");
        }
        t > 10.2
    }
}
