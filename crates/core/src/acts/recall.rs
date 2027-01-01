//! It brings up an old account: in passing, out of its notebook, or with a photograph (which: grow/old.rs).
use super::big::{fetch, grasp, shifted, sit, Things, FETCH};
use super::keys::{k, osc};
use super::{Act, Ctx, Flow, Room};
use crate::canvas::{capsule, ink, round_box, Canvas};
use crate::fx::Bit;
use crate::grow::{self, card};
use crate::mien;
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::props::crayon;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::text;
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Mat2, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// It looks somewhere else, and says it.
    Passing,
    /// It is all written down.
    Book,
    /// There is a picture, too. On that it is small.
    Photo,
}

/// For the studio.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let way = match with {
        "" | "passing" => Way::Passing,
        "book" => Way::Book,
        "photo" => Way::Photo,
        _ => return None,
    };
    Some(Box::new(grow::old::sample(way)))
}

/// Its notebook: two leaves go over the top, and one of them comes back; it reads; turns the page to us, crosses that out; has a look at us,
/// and writes it down again; and away.
const LICKS: f32 = 1.20;
const LEAVES: [f32; 2] = [1.70, 2.00];
const BACK: f32 = 2.62;
const READS: f32 = 3.05;
const SHOWS: f32 = 5.05;
const STRIKES: f32 = 5.75;
const PEEKS: f32 = 6.65;
const TRACES: f32 = 7.15;
const SHUTS: f32 = 8.35;
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.45, Pop, 1.3, 0.3), (LEAVES[0], Rustle, 1.6, 0.6), (LEAVES[1], Rustle, 1.75, 0.6), (BACK, Rustle, 1.4, 0.6), (STRIKES, Slide, 1.7, 0.4), (STRIKES + 0.30, Tick, 1.0, 0.5),
    (TRACES, Tick, 1.7, 0.35), (TRACES + 0.2, Tick, 1.8, 0.35), (TRACES + 0.4, Tick, 1.6, 0.35), (TRACES + 0.65, Tick, 1.8, 0.4), (SHUTS + 0.05, Rustle, 1.2, 0.5),
];
/// The photograph: held out to us; it sees it itself; sits on it; nobody looks; its cheek on it; oh, you are still there.
const SEES: f32 = 2.05;
const SITS: f32 = 2.75;
const MOVES: f32 = 5.35;
const LOVES: f32 = 6.75;
const CAUGHT: f32 = 8.35;
const HIDES: f32 = 8.70;
/// Pressed in the middle of reading: it pushes the book over to them; and puts it away; and behind its back it goes on writing.
const GIVES: f32 = 1.35;
const WRITES: f32 = GIVES + FETCH + 0.05;
const DONE: f32 = WRITES + 1.35;

pub struct Recall {
    way: Way,
    words: String,
    /// The corner of the page: "第12天"; and what stands on it.
    nth: String,
    entry: String,
    shot: Option<card::Shot>,
    print: Option<Canvas>,
    pad: Option<Board>,
    side: f32,
    t: f32,
    /// They have pressed it, so long ago.
    poked: Option<f32>,
    out: bool,
    holds: [Reach; 2],
    things: Things,
}

impl Recall {
    pub fn new(way: Way, words: String, nth: String, entry: String, shot: Option<card::Shot>) -> Self {
        let size = match way { Way::Passing => None, Way::Book => Some(PAGE), Way::Photo => Some(PRINT) };
        Recall {
            way, words, nth, entry, shot, print: None, pad: size.map(|s| Board::new(s, -0.5 * s.y, Stuff::Paper)),
            side: 0.0, t: 0.0, poked: None, out: false, holds: Default::default(), things: Things::default(),
        }
    }

    fn passes(&mut self, c: &mut Ctx) -> bool {
        let (t, s) = (self.t, self.side);
        // Over there is something. Its eyes get narrow; and only then its head comes round.
        let there = k!(t; 0.05 0, 0.50 1, 1.35 1, 2.05 0, 3.75 0, 4.35 1, 5.1 1, 5.5 0);
        let slit = smooth(0.70, 1.35, t) * smooth(4.45, 4.25, t);
        let p = &mut *c.pose;
        p.curious = 1.0 - smooth(0.0, 0.3, t) * smooth(5.5, 5.2, t);
        mien::CALM.looking(0.8 * s * there.max(0.0), 0.35 * there.max(0.0)).on(p, 1.0);
        p.head.y += 0.62 * s * there;
        p.yaw += 0.16 * s * there;
        p.head.z += 0.07 * s * slit;
        p.head.x -= 0.10 * slit;
        p.crane.z += 0.05 * slit;
        for e in &mut p.face.eye {
            (e.upper, e.lower) = (lerp(e.upper, 0.20, slit), lerp(e.lower, 0.10, slit));
        }
        p.face.smile = lerp(p.face.smile, -0.35, slit);
        // A tune, and what a nice ceiling.
        let hums = hold(t - 4.45, 0.95, 0.15, 0.2);
        p.face.purse = p.face.purse.max(hums);
        p.head.z += 0.06 * s * osc(t, 1.4) * hums;
        if c.at(2.0) {
            c.say(&self.words);
        }
        t > 5.6
    }

    #[optimize(size)]
    fn tells(&mut self, c: &mut Ctx) -> bool {
        let (t, s) = (self.t, self.side);
        c.score(t - c.dt, t, SCORE);
        if c.at(READS) {
            c.say(&self.words);
        }
        if c.at(SHUTS + 0.15) {
            grow::tell(c, "old.settle");
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        self.out = fetch(p, if t < SHUTS { t } else { SHUTS + FETCH - t }, s);
        let holds = smooth(0.40, 0.55, t) * smooth(SHUTS + 0.70, SHUTS + 0.55, t);
        // Down into it.
        let in_it = smooth(1.05, 1.20, t) * smooth(SHOWS + 0.10, SHOWS - 0.10, t);
        let run = ((t - READS) / 0.7).rem_euclid(1.0);
        let run = part(0.0, 0.72, run) - smooth(0.72, 1.0, run);
        let reads = hold(t - READS + 0.1, 1.55, 0.12, 0.15);
        mien::KEEN.shut().looking(0.7 * (1.0 - 2.0 * run) * reads, -0.9).on(p, in_it);
        p.head.x -= 0.20 * in_it;
        p.head.y += 0.07 * (1.0 - 2.0 * run) * reads;
        p.beak = p.beak.max(0.30 * reads * osc(t, 2.6).abs());
        let licks = hold(t - LICKS, 0.42, 0.12, 0.12);
        (p.beak, p.face.tongue) = (lerp(p.beak, 0.22, licks), licks);
        // Too far.
        mien::SURPRISED.looking(0.0, -0.9).on(p, hold(t - 2.30, 0.36, 0.05, 0.1));
        // And there you have it, black on white: at us, over the brim.
        let looks = hold(t - READS - 1.45, 0.50, 0.08, 0.10);
        mien::HUFFY.looking(0.0, 0.1).on(p, looks);
        p.head.x += 0.16 * looks;
        p.cheek = [0.0; 2];
        // Never mind. It is generous.
        let grand = smooth(SHOWS, SHOWS + 0.2, t) * smooth(PEEKS + 0.05, PEEKS - 0.10, t);
        mien::BLISS.on(p, grand);
        p.head.x += 0.14 * grand;
        p.head.z += 0.08 * s * grand;
        let strike = smooth(STRIKES, STRIKES + 0.28, t);
        // Do they look? They do not.
        let peeks = hold(t - PEEKS, 0.55, 0.08, 0.08);
        mien::SMUG.looking(-0.1 * s, 0.15).on(p, peeks);
        p.head.y += 0.34 * s * smooth(PEEKS - 0.1, PEEKS + 0.1, t) * smooth(SHUTS, SHUTS - 0.2, t);
        let traces = self.traces();
        mien::KEEN.looking(0.35 * s, -1.0).on(p, traces);
        p.head.x -= 0.20 * traces;
        mien::SMUG.on(p, smooth(SHUTS - 0.05, SHUTS + 0.1, t));
        p.tail.x += 0.4 * osc(t, 3.0) * traces;
        // One wing keeps it; the tip of the other one is wet, or is the pencil.
        let (raise, _) = self.stands(c.pose);
        for m in [1.0f32, -1.0] {
            let mut h = grasp(c, m, 0.33, 0.56 + raise, holds);
            h.to.z += 0.12;
            if m == s {
                let beak = Rig::drawn(c.pose, c.soft, vec3(0.05 * m, 1.06, 1.0));
                let flips = LEAVES.map(|a| bump(part(a - 0.05, a + 0.32, t))).iter().sum::<f32>() + bump(part(BACK - 0.05, BACK + 0.32, t));
                let over = Rig::drawn(c.pose, c.soft, vec3(0.10 * m, 1.02, 0.95));
                let mid = Rig::drawn(c.pose, c.soft, vec3(0.0, 0.50, 1.15)) + Vec3::Y * raise;
                let pen = self.pen();
                // (From there its crayon has to do the rest.)
                let hand = mid + vec3((0.52 - 0.12 * strike) * m, 0.06, 0.0);
                h.to = h.to.lerp(over, flips.min(1.0)).lerp(beak, licks).lerp(hand + 0.03 * vec3(osc(t, 1.7), osc(t, 5.0), 0.0) * traces, pen.max(traces));
                let along = vec3(-0.75 * m, 0.45, 0.25);
                h.along = h.along.lerp(along, licks.max(pen).max(traces).max(flips.min(1.0)));
            }
            self.holds[if m > 0.0 { 0 } else { 1 }] = h;
        }
        t > SHUTS + FETCH + 0.35
    }
    /// How high the notebook is held, and how far round it is turned: 1 its cover is towards us, 0 the page.
    fn stands(&self, _p: &Pose) -> (f32, f32) {
        let t = self.t;
        let shown = smooth(SHOWS - 0.05, SHOWS + 0.35, t) * smooth(SHUTS + 0.05, SHUTS + 0.35, t).mul_add(-1.0, 1.0);
        (0.05 * shown, 1.0 - shown)
    }

    /// It has its crayon out, and that is at work once more.
    fn pen(&self) -> f32 {
        hold(self.t - STRIKES + 0.35, SHUTS - STRIKES + 0.35, 0.2, 0.15)
    }
    fn traces(&self) -> f32 {
        hold(self.t - TRACES, SHUTS - TRACES - 0.05, 0.10, 0.10)
    }

    /// All right, all right. It pushes it over to them.
    #[optimize(size)]
    fn gives(&mut self, c: &mut Ctx, u: f32) -> bool {
        let s = self.side;
        c.score(u - c.dt, u, &[(0.05, Slide, 1.3, 0.4), (GIVES, Rustle, 1.2, 0.5), (WRITES + 0.25, Tick, 1.7, 0.35), (WRITES + 0.45, Tick, 1.8, 0.35), (WRITES + 0.62, Tick, 1.6, 0.35), (WRITES + 0.85, Tick, 1.2, 0.5)]);
        if u - c.dt < 0.22 && u >= 0.22 {
            grow::tell(c, "old.poked");
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        let away = u - GIVES;
        self.out = if away > 0.0 { fetch(p, FETCH - away, s) } else { true };
        let push = hold(u, GIVES, 0.25, 0.25);
        mien::RESIGNED.looking(-0.7 * s, 0.3).on(p, smooth(0.0, 0.12, u));
        p.head.y -= 0.34 * s * push;
        p.lean.x -= 0.12 * push;
        // Its wings are behind its back. They are very quiet there.
        let w = hold(u - WRITES + 0.1, 1.35, 0.18, 0.2);
        mien::SMUG.looking(0.9 * s, 0.4).on(p, smooth(GIVES + 0.7, GIVES + 1.0, u));
        p.head.y += 0.20 * s * w;
        p.yaw += 0.42 * s * w;
        for (i, wing) in p.wing.iter_mut().enumerate() {
            wing.raise += (0.45 + if i == 0 { 0.07 * osc(u, 6.5) } else { 0.0 }) * w;
            wing.swing -= 1.25 * w;
        }
        p.tail.x += 0.35 * osc(u, 6.5) * w;
        p.lean.z += 0.012 * osc(u, 6.5) * w;
        let grip = smooth(0.5, 0.3, away);
        self.holds = [1.0, -1.0].map(|m| {
            let mut h = grasp(c, m, 0.33, 0.52, grip);
            h.to.z += 0.12 + 0.22 * push;
            h
        });
        u > DONE
    }

    #[optimize(size)]
    fn shows(&mut self, c: &mut Ctx) -> bool {
        let (t, s) = (self.t, self.side);
        if c.at(SITS + 0.55) {
            c.say(&self.words);
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        self.out = fetch(p, if t < HIDES { t } else { HIDES + FETCH - t }, s);
        // Look at that! That is
        let proud = smooth(1.0, 1.15, t) * smooth(SEES + 0.05, SEES - 0.05, t);
        mien::BLISS.on(p, proud);
        p.face.smile = lerp(p.face.smile, 1.0, proud);
        p.head.x += 0.16 * proud;
        p.head.z += 0.06 * osc(t, 1.6) * proud;
        // it, when it was small.
        let down = hold(t - SEES, 0.42, 0.10, 0.05);
        mien::CURIOUS.looking(0.0, -1.0).on(p, down);
        p.head.x -= 0.24 * down;
        mien::STARTLED.looking(0.0, -0.4).on(p, hold(t - SEES - 0.36, 0.48, 0.04, 0.12));
        // Down with it, and down on it.
        let hop = part(SITS - 0.08, SITS + 0.34, t);
        p.at.y += 0.34 * bump(hop);
        let sat = smooth(SITS + 0.18, SITS + 0.36, t) * smooth(MOVES + 0.95, MOVES + 0.62, t);
        sit(p, sat);
        p.at.y += 0.06 * sat;
        p.squash *= 1.0 - 0.09 * hold(t - SITS - 0.33, 0.22, 0.04, 0.16);
        let sits = smooth(SITS + 0.35, SITS + 0.5, t) * smooth(MOVES + 0.05, MOVES - 0.05, t);
        let casual = k!(t; 3.3 -1, 4.2 -1, 4.45 1, 5.3 1);
        mien::SMUG.looking(0.9 * s * casual, 0.45).on(p, sits);
        p.head.y += 0.36 * s * casual * sits;
        p.face.purse = p.face.purse.max(0.8 * hold(t - 3.9, 1.2, 0.15, 0.2));
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.pitch += 0.16 * osc(t + 0.25 * m, 0.9) * sat * sits;
        }
        // Nobody? Off it, by one half of its behind.
        let shifts = smooth(MOVES, MOVES + 0.28, t) * smooth(MOVES + 0.95, MOVES + 0.68, t);
        let x = c.spot.x - c.area.x;
        let free = if s > 0.0 { c.area.w - x } else { x } / c.unit - 1.15;
        p.at.x += free.clamp(0.10, 0.34) * s * shifts;
        p.roll -= 0.12 * s * shifts;
        let peeks = hold(t - MOVES - 0.10, 0.95, 0.12, 0.1);
        mien::TOUCHED.looking(-0.7 * s, -1.0).on(p, peeks);
        p.head += vec3(-0.26, -0.36 * s, 0.0) * peeks;
        // Its cheek on its own cheek.
        let loves = smooth(LOVES - 0.30, LOVES, t) * smooth(CAUGHT + 0.05, CAUGHT - 0.03, t);
        mien::BLISS.on(p, loves);
        p.head.z += (0.20 + 0.045 * osc(t, 1.7)) * s * loves;
        p.head.x -= 0.08 * loves;
        p.lean.z += 0.04 * s * loves + 0.02 * osc(t, 0.85) * loves;
        p.face.blush += 0.5 * loves;
        // You have seen nothing.
        mien::STARTLED.on(p, smooth(CAUGHT, CAUGHT + 0.06, t) * smooth(HIDES + 0.15, HIDES, t));
        mien::SMUG.looking(-0.8 * s, 0.3).on(p, smooth(HIDES + 0.5, HIDES + 0.8, t));
        if self.t - c.dt < SITS + 0.33 && self.t >= SITS + 0.33 {
            c.soft.bounce(-1.6);
            c.soft.kick(Node::Belly, vec3(0.0, -0.7, 0.0));
            c.fx.pop(Bit::Puff, vec2(0.45 * s, 0.12), c.rng);
        }
        if c.at(CAUGHT) {
            c.soft.bounce(1.0);
        }
        let (a, b) = (smooth(0.40, 0.55, t) * smooth(SITS + 0.10, SITS, t), smooth(LOVES - 0.45, LOVES - 0.25, t) * smooth(HIDES + 0.70, HIDES + 0.55, t));
        self.holds = [1.0, -1.0].map(|m| {
            let mut h = grasp(c, m, 0.36, 0.56 + 0.05 * proud, a.max(b));
            h.to.z += 0.12;
            h.to += (vec3(-0.42 * s + 0.30 * m, 0.72, 0.92) - h.to) * loves;
            h
        });
        t > HIDES + FETCH + 0.3
    }

    /// Where it is, on the stage, and how large: number 0 is its notebook, or the photograph.
    fn place(&self, rig: &Rig) -> Affine3A {
        let chest = rig.hook(Hook::Chest);
        let t = self.t;
        let hand = |up: f32, out: f32, nods: f32, round: f32| shifted(chest, vec3(0.0, up, out), Quat::from_rotation_y(round) * Quat::from_rotation_x(nods));
        if let Some(u) = self.poked {
            let push = hold(u, GIVES, 0.25, 0.25);
            return hand(-0.28 - 0.06 * push, 0.44 + 0.30 * push, -0.25 - 0.45 * push, 0.0);
        }
        if self.way == Way::Book {
            let (raise, round) = self.stands(&Pose::default());
            // (Its cover leans to us, as what is read does; the page is held upright.)
            return hand(-0.30 + raise, 0.44, lerp(-0.12, 0.42, round), PI * round * self.side);
        }
        let shows = smooth(1.0, 1.2, t) * smooth(SEES, SEES - 0.2, t);
        let held = hand(-0.30 + 0.06 * shows, 0.46 + 0.08 * shows, -0.14, 0.0);
        let flat = Affine3A::from_rotation_translation(Quat::from_rotation_y(0.22 * self.side) * Quat::from_rotation_x(0.10 - FRAC_PI_2), vec3(0.0, 0.05, 0.52));
        // Its cheek leans on it.
        let face = rig.hook(Hook::Face);
        let on = shifted(face, vec3(-0.66 * self.side, -0.42, 0.10), Quat::from_rotation_y(-0.35 * self.side) * Quat::from_rotation_z(-0.12 * self.side));
        let falls = smooth(SITS - 0.05, SITS + 0.18, t);
        let mut at = super::big::between(&held, &flat, falls);
        let up = smooth(LOVES - 0.45, LOVES - 0.02, t);
        at = super::big::between(&at, &on, up);
        at.translation.z += 0.25 * bump(up);
        super::big::between(&at, &held, smooth(HIDES - 0.12, HIDES + 0.12, t))
    }

    /// What stands on the page: how far that is crossed out (in fifths), and it has been written once more.
    fn page(&self) -> (u8, bool) {
        let t = if self.poked.is_some() { 0.0 } else { self.t };
        ((5.0 * smooth(STRIKES, STRIKES + 0.28, t)).round() as u8, t > TRACES + 0.55)
    }
    #[optimize(size)]
    fn writes(&self, c: &mut Canvas, f: f32) {
        let (struck, again) = self.page();
        let (w, h) = (c.w as f32, c.h as f32);
        binds(c, f);
        let size = 0.115 * f;
        let wide = text::measure(&self.nth, size).x;
        text::write(c, vec2(w - wide - 0.09 * f, 0.205 * f), size, ink(0xB0642C, 1.0), &self.nth);
        let lines: Vec<&str> = self.entry.split(' ').collect();
        let y = |k: usize| 0.65 * h + (k as f32 - 0.5 * (lines.len() - 1) as f32) * 0.205 * f;
        for (k, l) in lines.iter().enumerate() {
            let size = (0.19 * f).min(0.19 * f * (w - 0.18 * f) / text::measure(l, 0.19 * f).x);
            let at = vec2(0.5 * (w - text::measure(l, size).x), y(k));
            match (struck > 0, again) {
                (_, true) => text::write_heavy(c, at, size, ink(RED, 1.0), l),
                _ => text::write(c, at, size, ink(0x5B4030, 1.0), l),
            }
        }
        let red = ink(RED, if again { 0.30 } else { 0.95 });
        if struck > 0 {
            let far = struck as f32 / 5.0;
            let (a, b) = (vec2(0.88 * w, 0.50 * h), vec2(0.12 * w, 0.72 * h));
            c.shape(a, w, red, |p| capsule(p, Vec2::ZERO, (b - a) * far, 0.022 * f));
        }
        if again {
            c.shape(vec2(0.2 * w, 0.91 * h), w, ink(RED, 1.0), |p| capsule(p, Vec2::ZERO, vec2(0.6 * w, -0.02 * f), 0.016 * f));
        }
    }
}

/// How large the notebook and the photograph are (duck units).
const PAGE: Vec2 = vec2(0.72, 0.80);
const PRINT: Vec2 = vec2(0.70, 0.88);

const RED: u32 = 0xD8432C;

/// The wire at the top, through which the leaves go.
fn binds(c: &mut Canvas, f: f32) {
    let w = c.w as f32;
    for i in 0..6 {
        let at = vec2(w * (0.15 + 0.14 * i as f32), 0.075 * f);
        c.shape(at, 0.1 * f, ink(0x6E7F8C, 1.0), |p| capsule(p, vec2(0.0, -0.05) * f, vec2(0.0, 0.03) * f, 0.013 * f));
    }
}
/// Its cover: from outside.
fn cover(c: &mut Canvas, f: f32) {
    let (w, h) = (c.w as f32, c.h as f32);
    c.shape(vec2(w, h) * 0.5, w + h, ink(0x5FA39C, 1.0), |p| (p.abs() - vec2(w, h)).max_element());
    c.shape(vec2(0.5 * w, 0.68 * h), w, ink(0xFFF3D6, 1.0), |p| round_box(p, vec2(0.23, 0.13) * f, 0.03 * f));
    let size = 0.17 * f;
    text::write_heavy(c, vec2(0.5 * w - 0.5 * text::measure("旧账", size).x, 0.68 * h), size, ink(0xB0502C, 1.0), "旧账");
    binds(c, f);
}

impl Act for Recall {
    fn name(&self) -> &'static str {
        "recall"
    }
    /// Pressed while it reads, it has an answer to that. (Else any other answer will do.)
    fn firm(&self) -> bool {
        self.way == Way::Book && (self.poked.is_some() || self.t > 0.9 && self.t < SHUTS)
    }
    fn lifts(&self) -> bool {
        true
    }
    fn room(&self) -> Room {
        Room { down: 0.6, ..Room::default() }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
            // (At the edge of the screen the photograph is held to the cheek that is further in.)
            let x = c.spot.x - c.area.x;
            if self.way == Way::Photo && x.min(c.area.w - x) < 1.8 * c.unit {
                self.side = if x + x > c.area.w { 1.0 } else { -1.0 };
            }
        }
        (self.t, self.holds, self.out) = (c.t, Default::default(), false);
        if let Some(shot) = self.shot.filter(|_| self.print.is_none()) {
            match c.desk.print.take_if(|p| p.0 == shot) {
                Some(p) => self.print = Some(p.1),
                None => c.desk.wants = Some(shot),
            }
        }
        let presses = self.firm() && c.poke.is_some();
        if presses || self.poked.is_some() {
            self.poked = Some(self.poked.map_or(0.0, |u| u + c.dt));
        }
        let over = match (self.poked, self.way) {
            (Some(u), _) => self.gives(c, u),
            (_, Way::Passing) => self.passes(c),
            (_, Way::Book) => self.tells(c),
            _ => self.shows(c),
        };
        if over { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let Some(pad) = self.pad.as_ref().filter(|_| self.out) else { return };
        let place = self.things.put(0, self.place(rig));
        if let Some(print) = &self.print {
            let photo = |c: &mut Canvas, f: f32| {
                let (w, h) = (c.w as f32, c.h as f32);
                // (Whoever is small there is taken from nearer.)
                let near = if self.shot.is_some_and(|s| s.stage == 0) { 1.45 } else { 1.0 };
                let k = near * w / print.w as f32;
                c.place(print, vec2(0.5 * print.w as f32, print.h as f32), vec2(0.5 * w, h - 0.13 * f), Mat2::from_diagonal(Vec2::splat(k)), 1.0);
                let rim = vec2(0.5 * w - 0.055 * f, 0.5 * h - 0.10 * f);
                c.shape(vec2(0.5 * w, 0.5 * h - 0.045 * f), w + h, ink(0xFFFCF2, 1.0), |p| -round_box(p, rim, 0.06 * f));
                let size = 0.10 * f;
                text::write(c, vec2(0.5 * (w - text::measure(&self.nth, size).x), h - 0.085 * f), size, ink(0x9A7450, 1.0), &self.nth);
            };
            return pad.draw(rig, &(place * Affine3A::from_scale(vec3(1.0, 1.0, 0.45))), Side::Drawn("photo", &photo), Side::Bare, cam);
        }
        if self.way == Way::Photo {
            return pad.draw(rig, &(place * Affine3A::from_scale(vec3(1.0, 1.0, 0.45))), Side::Bare, Side::Bare, cam);
        }
        let name = format!("page {:?}", self.page());
        pad.draw(rig, &place, Side::Drawn(&name, &|c, f| self.writes(c, f)), Side::Drawn("cover", &cover), cam);
        let pen = self.pen();
        if pen > 0.05 && self.poked.is_none() {
            let (s, k) = (self.side, self.traces());
            let line = vec3(lerp(0.27, -0.27, smooth(STRIKES, STRIKES + 0.28, self.t)) * s, lerp(0.0, -0.20, smooth(STRIKES, STRIKES + 0.28, self.t)) * s.max(0.0) - 0.1 * (-s).max(0.0), 0.06);
            // (Not over the word, while it only looks.)
            let rests = smooth(STRIKES + 0.30, STRIKES + 0.55, self.t) * (1.0 - k);
            let line = line.lerp(vec3(0.36 * s, -0.32, 0.06), rests);
            let small = vec3(0.24 * osc(self.t, 1.1), -0.10 + 0.10 * osc(self.t, 2.9), 0.06);
            let tip = place.transform_point3(line.lerp(small, k));
            let hand = rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR }).translation;
            crayon::draw(rig, &crayon::At { tip, up: (Vec3::from(hand) - tip).normalize_or(Vec3::Y) + vec3(0.0, 0.25, 0.35), size: 1.25 * pen, left: 0.8 }, [RED; 2], cam);
        }
        // The leaves: they go over the brim, and hang down on the other side.
        if self.poked.is_some() || self.t > SHUTS {
            return;
        }
        let over = |i: usize| {
            let a = LEAVES[i];
            smooth(a, a + 0.28, self.t) - if i == 1 { smooth(BACK, BACK + 0.28, self.t) } else { 0.0 } - if i == 0 { smooth(SHOWS + 0.2, SHOWS + 0.45, self.t) } else { 0.0 }
        };
        for i in 0..2 {
            let k = over(i);
            if k <= 0.01 {
                continue;
            }
            // (All the way round: up, over, and down again. There it curls up.)
            let (long, thick) = (lerp(0.94, 0.40, k), lerp(0.05, -0.065 - 0.012 * i as f32, k));
            let leaf = shifted(place, vec3(0.0, 0.5 * PAGE.y - 0.02, thick), Quat::from_rotation_x(-TAU * k)) * Affine3A::from_scale_rotation_translation(vec3(0.95, long, 0.12), Quat::IDENTITY, vec3(0.0, -0.5 * PAGE.y * long, 0.0));
            pad.draw(rig, &leaf, Side::Drawn("leaf", &binds), Side::Drawn("leaf", &binds), cam);
        }
    }
}
