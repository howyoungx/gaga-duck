//! An assistant lives in the page around it, and the duck is its body: whatever that is at, people see it in the duck. It thinks, it types, it
//! talks, it tries again, it holds up a question, and in the end it is proud, or it is not its fault.
//!
//! The page says what goes on (`Pet::aide`). The first five last until it says something else, and while they do the duck does nothing of its
//! own accord: no walk, no little scenes, no chatter, and no bed. The last three are played once. Whatever people do with the duck comes first;
//! afterwards it goes on by itself (`begins`, asked in brain.rs). Not a word and not a sound of all this: the page has the words.
use super::keys::{k, osc};
use super::{descend, gesture, keepy, Act, Ctx, Flow, Room};
use crate::canvas::{capsule, ink, Canvas};
use crate::fx::{self, Bit};
use crate::mesh::Mesh;
use crate::mien;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::props::desk;
use crate::props::line::Line;
use crate::raster::hex;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Paint, Rig};
use crate::soft::Node;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "aide";
/// The page's numbers for what the assistant is at.
pub const STATES: [&str; 9] = ["idle", "thinking", "running", "writing", "retry", "waiting", "ok", "stopped", "error"];
const THINKS: u32 = 1;
const RUNS: u32 = 2;
const WRITES: u32 = 3;
const TRIES: u32 = 4;
const WAITS: u32 = 5;
const DONE: u32 = 6;
const STOPPED: u32 = 7;
const FAILED: u32 = 8;

/// So long the last three are.
#[optimize(size)]
fn lasts(state: u32) -> f32 {
    match state {
        DONE => 2.5,
        STOPPED => 2.3,
        FAILED => 3.0,
        _ => f32::MAX,
    }
}
/// Nothing is cut shorter than this: an assistant changes its mind faster than anybody can look.
const LEAST: f32 = 0.7;
/// What was played once is no news any more after so many seconds (it has slept, say).
const STALE: f64 = 30.0;

/// What the page has said, and what of that is still to be seen.
#[derive(Clone, Copy, Debug, Default)]
pub struct Order {
    said: u32,
    pub(crate) now: u32,
    at: f64,
}

impl Pet {
    /// What the assistant is at (its place in `STATES`; whatever else: nothing). Said twice it does not begin again. True: that is to be
    /// seen, now or in a moment. False: the duck is asleep or away, or people have something else with it; it is kept in mind.
    pub fn aide(&mut self, state: u32) -> bool {
        let state = if state > FAILED { 0 } else { state };
        if state != self.aide.said {
            self.aide.said = state;
            // (What is played once is played to its end.)
            if state > 0 || self.aide.now < DONE {
                (self.aide.now, self.aide.at) = (state, self.now.unix);
            }
        }
        self.aide.now > 0 && (self.doing() == NAME || free(self))
    }
}

/// Is there nothing that comes before the assistant? (What only takes a moment, as a pinch does, counts as nothing.)
#[optimize(size)]
fn free(p: &Pet) -> bool {
    let brief = matches!(p.doing(), "held" | "react" | "snap" | "here" | "hello");
    let held = p.held() || p.brain.to_bed || p.brain.wish.is_some() || p.brain.menu > 0.0;
    let theirs = p.holds() || p.brooding().is_some() || p.guest.is_some() || matches!(p.doing(), "edge" | "egg" | keepy::NAME | descend::NAME | super::ceiling::NAME | super::daily::BITE);
    !(held || theirs || p.hidden || p.world.hush || p.asleep() || p.gone().is_some()) && (brief || !p.busy())
}

/// Asked by the brain before it thinks of anything else: the assistant is at something, and the duck can show that now.
#[optimize(size)]
pub(crate) fn begins(p: &mut Pet) -> Option<Box<dyn Act>> {
    if p.aide.now >= DONE && p.doing() != NAME && (p.now.unix - p.aide.at).abs() > STALE {
        p.aide.now = 0;
    }
    (p.aide.now > 0 && p.doing() != NAME && !matches!(p.doing(), "held" | "react" | "snap") && free(p)).then(|| Box::new(Aide::new(p.aide.now)) as Box<dyn Act>)
}

/// By its name, for the studio: that is as good as if the page had said so.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let state = STATES.iter().position(|s| *s == with)?.max(1) as u32;
    Some(Box::new(Aide { says: true, ..Aide::new(state) }))
}

pub struct Aide {
    state: u32,
    says: bool,
    t: f32,
    /// Its things: so much of them is there, and since when they are being put away.
    there: f32,
    gone: f32,
    reach: [Reach; 2],
    /// What its wings were at when this began: they go over from there.
    had: [Reach; 2],
    board: Option<Board>,
    /// Where that is.
    place: Affine3A,
}

/// The plate with the question, and the keys: how large.
const PLATE: glam::Vec2 = vec2(0.50, 0.48);
const KEYS: glam::Vec2 = vec2(0.92, 0.38);
/// The table on which those lie is smaller than the one it goes to work at.
const SMALL: f32 = 0.74;
/// One round of its typing, of its trying, and of its waiting.
const ROUND: f32 = 6.6;
const AGAIN: f32 = 5.0;
const CALLS: f32 = 7.0;
/// When it fans the smoke away, and when its curl comes undone.
const FANS: f32 = 1.15;
const UNDONE: f32 = 2.15;

impl Aide {
    #[optimize(size)]
    fn new(state: u32) -> Aide {
        let board = match state {
            RUNS => Some(Board::new(KEYS, -0.5 * KEYS.y, Stuff::Paper)),
            WAITS => Some(Board::new(PLATE, 0.0, Stuff::Paper)),
            _ => None,
        };
        Aide { state, says: false, t: 0.0, there: 0.0, gone: 0.0, reach: [Reach::default(); 2], had: [Reach::default(); 2], board, place: Affine3A::IDENTITY }
    }

    /// Head in the air, the tip of a wing at its beak, and its curl goes round and round.
    #[optimize(size)]
    fn thinks(&mut self, p: &mut Pose, t: f32) {
        let u = t % 9.0;
        p.head = vec3(0.03 + 0.02 * osc(t, 0.13), 0.35 + 0.04 * osc(t, 0.09), -0.20 + 0.03 * osc(t, 0.11));
        p.lean = vec3(0.0, 0.10, -0.04 + 0.015 * osc(t, 0.11));
        let (s, c) = (t * 0.32 * TAU).sin_cos();
        p.tuft = vec2(0.34 * c, 0.34 * s) * smooth(0.0, 0.8, t);
        // Now and then its eyes go round, too; or it looks for the word on the other side.
        let (round, other) = (hold(u - 3.2, 1.0, 0.12, 0.12), hold(u - 6.3, 1.5, 0.25, 0.25));
        let (rs, rc) = (part(3.2, 4.2, u) * TAU).sin_cos();
        mien::CURIOUS.looking(lerp(-0.45, 0.8, other), 1.0).put(p);
        p.face.look = [lerp(p.face.look[0], 0.9 * rs - 0.45 * rc, round), lerp(p.face.look[1], 0.9 * rc, round)];
        p.beak = 0.0;
        // Tap, tap.
        let taps = bump(part(1.2, 1.45, u)) + bump(part(1.55, 1.80, u)) + bump(part(5.2, 5.45, u));
        self.reach[0] = Reach { to: vec3(0.36, 0.99 - 0.06 * taps, 0.66 + 0.03 * taps), along: vec3(-0.45, 0.85, 0.25), out: vec3(0.45, -0.1, 0.85), round: 0.0, grip: smooth(0.0, 0.35, t) };
    }

    /// Head down and both wings on the keys; then the big one; and it wipes its brow, or sees whether anybody looks.
    #[optimize(size)]
    fn runs(&mut self, c: &mut Ctx, t: f32, e: f32) {
        let (u, n) = (t % ROUND, (t / ROUND) as u32);
        self.there = back_out(part(0.0, 0.40, t));
        let k = smooth(0.0, 0.35, t);
        const SLAM: f32 = 4.55;
        // Two runs of letters, as quick as it can.
        let types = (hold(u, 2.3, 0.10, 0.12) + hold(u - 2.65, 1.45, 0.10, 0.12)) * k;
        let slam = hold(u - SLAM + 0.28, 0.42, 0.22, 0.12);
        let (wipes, peeks) = if n % 2 == 0 { (hold(u - 5.0, 1.35, 0.25, 0.25), 0.0) } else { (0.0, hold(u - 5.0, 1.2, 0.12, 0.15)) };
        self.place = Affine3A::from_scale_rotation_translation(Vec3::splat(self.there.max(1e-3)), Quat::from_rotation_x(-0.72), vec3(0.0, desk::TOP * SMALL + 0.16, 0.98));
        let beat = t * 4.6 * lerp(0.6, 1.0, e);
        for (i, m) in [1.0f32, -1.0].into_iter().enumerate() {
            let up = (0.5 + 0.5 * ((beat + 0.5 * i as f32) * TAU).sin()) * types;
            let wanders = 0.10 * osc(beat, 0.23 + 0.06 * i as f32);
            let own = if i == 0 { slam } else { 0.0 };
            let to = self.place.transform_point3(vec3(0.27 * m + wanders * types, 0.06 + 0.03 * own, 0.05 + 0.15 * up + 0.34 * own));
            self.reach[i] = Reach { to, along: vec3(-0.35 * m, -0.45, 0.8), out: vec3(0.45 * m, 0.8, 0.3), round: 0.10, grip: k };
        }
        // Over its brow, from the middle outwards.
        let way = part(5.25, 6.05, u);
        let brow = vec3(lerp(-0.46, -0.84, way), 1.26 + 0.04 * bump(way), lerp(0.74, 0.50, way));
        let r = &mut self.reach[1];
        *r = Reach { to: r.to.lerp(brow, wipes), along: r.along.lerp(vec3(0.3, 0.9, 0.3), wipes), out: r.out.lerp(vec3(-0.5, 0.1, 0.85), wipes), round: 0.10, ..*r };
        let passes = |at: f32| u >= at && u - c.dt < at;
        if n % 2 == 0 && passes(5.75) {
            c.fx.pop(Bit::Sweat, vec2(-0.72, 1.45), c.rng);
        }
        if passes(SLAM) && t > 1.0 {
            c.soft.bounce(-0.9);
        }
        let p = &mut *c.pose;
        sits(p, k);
        // (However sad it is, its head does not hang into the keys.)
        p.life = 0.4;
        mien::KEEN.looking(0.5 * osc(t, 0.37), -0.70).put(p);
        // (Busy, not cross.)
        p.face.eye.iter_mut().for_each(|e| (e.upper, e.tilt) = (0.74, -0.05));
        mien::SMUG.looking(0.0, 0.2).on(p, peeks);
        mien::SQUINT.looking(0.0, 0.8).on(p, 0.8 * wipes);
        p.face.cross *= 1.0 - wipes;
        p.head = vec3(-0.15 + 0.15 * peeks + 0.10 * wipes + 0.10 * slam, 0.07 * osc(t, 0.37) * (1.0 - wipes), 0.03 * osc(beat, 0.5) * types + 0.20 * wipes);
        p.hips.x = 0.012 * osc(beat, 0.5) * types;
        p.squash *= 1.0 + 0.04 * slam;
    }

    /// It tells us all about it, with its wings. (What it says stands beside it.)
    #[optimize(size)]
    fn writes(&mut self, p: &mut Pose, t: f32, e: f32) {
        // A sentence, and a breath; and it does not begin twice with the same wing.
        const LONG: f32 = 3.1;
        let (u, n) = (t % LONG, (t / LONG) as usize);
        let talks = hold(u, LONG - 0.55, 0.10, 0.12);
        let lips = (0.5 + 0.5 * osc(t, 3.9)) * (0.65 + 0.35 * osc(t, 1.3));
        mien::SMILE.put(p);
        p.beak = talks * (0.10 + 0.55 * lips.max(0.0));
        p.face.smile = 0.6;
        let point = hold(u - 0.15, 1.35, 0.25, 0.30);
        let both = if n % 3 == 2 { hold(u - 1.45, 1.1, 0.22, 0.28) } else { 0.0 };
        let other = if n % 3 == 2 { 0.0 } else { hold(u - 1.55, 0.95, 0.20, 0.25) };
        let i = n % 2;
        for (w, a) in [(i, point.max(both)), (1 - i, other.max(both))] {
            p.wing[w].raise = a * e * (0.74 + 0.20 * osc(t + 0.13 * w as f32, 1.9));
            p.wing[w].swing = 0.55 * a;
        }
        let s = [1.0, -1.0][i];
        p.head = vec3(0.05 * talks * osc(t, 1.55) - 0.03, 0.10 * s * (point - other), 0.07 * s * (other - point));
        p.lean = vec3(-0.05 * talks, 0.05 * s * (point - other), 0.03 * s * (point - other));
        p.squash = 1.0 + 0.014 * talks * osc(t, 1.55);
        p.curious = 0.6;
    }

    /// It knocks at its own head, shakes itself, and it was never stuck, whatever anybody has seen.
    #[optimize(size)]
    fn tries(&mut self, p: &mut Pose, t: f32) {
        let u = t % AGAIN;
        let (pats, calm) = (hold(u, 1.45, 0.25, 0.20), smooth(3.0, 3.35, u) * smooth(AGAIN, AGAIN - 0.2, u));
        if (1.35..3.15).contains(&u) {
            gesture::pose("shake", p, u - 1.35, 1.0);
        }
        // Three knocks, and its head gives way to each.
        let knock = (0..3).map(|i| bump(part(0.30 + 0.34 * i as f32, 0.54 + 0.34 * i as f32, u))).sum::<f32>();
        self.reach[0] = Reach { to: vec3(0.84 - 0.16 * knock, 1.28, 0.52), along: vec3(-0.45, 0.9, 0.1), out: vec3(0.6, 0.1, 0.8), round: 0.0, grip: pats };
        mien::MONDAY.looking(0.5, 0.8).on(p, pats);
        p.head += vec3(0.0, 0.0, -0.16) * pats + vec3(0.0, -0.05, 0.13) * knock;
        p.squash *= 1.0 - 0.03 * knock;
        // Stuck? Who?
        let glance = hold(u - 4.05, 0.55, 0.10, 0.12);
        mien::SMUG.looking(lerp(-0.9, 0.0, glance), lerp(0.45, 0.0, glance)).on(p, calm);
        p.head += vec3(0.10, -0.30 * (1.0 - 0.7 * glance), 0.0) * calm;
        p.lean.x += 0.06 * calm;
        p.crane.y += 0.03 * calm;
        p.curious = 0.0;
    }

    /// On tiptoe, with a plate: well? Every now and then it waves that a little.
    #[optimize(size)]
    fn waits(&mut self, p: &mut Pose, t: f32) {
        let u = t % CALLS;
        self.there = back_out(part(0.05, 0.45, t));
        let calls = hold(u - 0.7, 1.2, 0.20, 0.45);
        let tip = smooth(0.1, 0.5, t) * (0.55 + 0.45 * calls);
        let waves = calls * osc(u - 0.7, 1.9);
        p.at.y = 0.075 * tip;
        for f in &mut p.foot {
            (f.pitch, f.at.y) = (-0.42 * tip, -0.03 * tip);
        }
        p.crane.y = 0.05 * tip;
        mien::TOUCHED.put(p);
        (p.face.tears, p.face.look) = (0.0, [0.0, 0.1]);
        p.face.brow = 0.5;
        p.head = vec3(0.04, 0.06, 0.10 + 0.03 * osc(t, 0.16));
        p.lean.z = 0.03 + 0.012 * osc(t, 0.16);
        // (The other wing keeps its balance.)
        p.wing[1].raise = 0.22 * tip + 0.16 * calls;
        p.curious = 0.35;
        let hand = vec3(1.00, 0.86 + 0.075 * tip + 0.05 * calls, 0.30);
        self.place = Affine3A::from_scale_rotation_translation(Vec3::splat(self.there.max(1e-3)), Quat::from_rotation_z(-0.07 + 0.13 * waves + 0.012 * osc(t, 0.16)), hand);
        self.reach[0] = Reach { to: hand, along: vec3(0.62, 0.72, 0.2), out: vec3(0.2, -0.35, 0.9), round: 0.0, grip: smooth(0.0, 0.35, t) };
    }

    /// Chest out, a hop, a smaller one, and a star for itself.
    #[optimize(size)]
    fn done(&mut self, c: &mut Ctx, t: f32, e: f32) {
        let (a, b) = (part(0.26, 0.66, t), part(0.76, 1.04, t));
        for (at, hard) in [(0.66, -2.6), (1.04, -1.7)] {
            if c.at(at) {
                c.soft.bounce(hard * e);
                c.soft.kick(Node::Belly, vec3(0.0, -1.6, 1.0) * e);
            }
        }
        if c.at(0.50) {
            c.fx.pop(Bit::Star, vec2(0.30, 1.55), c.rng);
        }
        let p = &mut *c.pose;
        let (air, proud) = (bump(a) + 0.5 * bump(b), hold(t - 0.2, 2.1, 0.25, 0.35));
        p.at.y = 0.36 * air * e;
        p.squash = k!(t; 0 1, 0.2 0.87, 0.34 1.08, 0.6 1.03, 0.72 0.90, 0.86 1.04, 1.02 1, 1.1 0.95, 1.3 1);
        for (i, w) in p.wing.iter_mut().enumerate() {
            (w.raise, w.swing) = (1.05 * air + 0.34 * proud + 0.05 * i as f32 * air, 0.55 * proud * (1.0 - air.min(1.0)));
        }
        p.lean.x = 0.13 * proud;
        p.crane.y = 0.05 * proud;
        p.head = vec3(0.12 * proud, 0.20 * hold(t - 1.2, 1.0, 0.2, 0.25), 0.0);
        mien::SMUG.looking(0.5 * smooth(1.1, 1.35, t), 0.1).on(p, proud);
        mien::LAUGH.on(p, 0.9 * hold(t - 0.2, 0.95, 0.12, 0.16));
        p.tail.x = 0.9 * osc(t, 4.0) * hold(t - 1.1, 0.8, 0.1, 0.3);
        p.curious = 0.0;
    }

    /// Both wings out, shoulders up: that was not me.
    #[optimize(size)]
    fn stops(&mut self, p: &mut Pose, t: f32, e: f32) {
        let (a, late) = (hold(t, 2.15, 0.26, 0.40), hold(t - 0.07, 2.05, 0.26, 0.40));
        for (i, w) in p.wing.iter_mut().enumerate() {
            let a = [a, late][i] * lerp(0.8, 1.0, e);
            (w.raise, w.swing, w.twist) = (0.98 * a - 0.10 * bump(part(0.3, 0.6, t)), 0.30 * a, 0.0);
        }
        p.squash = k!(t; 0 1, 0.12 1.03, 0.34 0.95, 0.55 0.97, 1.8 0.97, 2.2 1);
        p.crane.y = -0.06 * a;
        p.head = vec3(0.04, 0.0, 0.20) * late;
        p.lean.z = -0.03 * a;
        mien::SPEECHLESS.looking(0.6, 0.3).on(p, a);
        for (i, eye) in p.face.eye.iter_mut().enumerate() {
            eye.upper = lerp(eye.upper, [0.30, 0.42][i], a);
            eye.lower = lerp(eye.lower, 0.85, a);
        }
        (p.face.wry, p.face.brow, p.face.worry) = (0.6 * a, 0.7 * a, 0.6 * a);
        p.curious = 1.0 - a;
    }

    /// Its curl is in a knot, and smokes. It fans that away before anybody asks, and the knot springs open.
    #[optimize(size)]
    fn fails(&mut self, c: &mut Ctx, t: f32) {
        self.there = back_out(part(0.08, 0.34, t)) * smooth(UNDONE + 0.10, UNDONE, t);
        if c.at(0.08) {
            c.soft.bounce(1.6);
        }
        if c.at(UNDONE) {
            c.soft.kick(Node::Tuft, vec3(-3.0, 2.0, 0.0));
            c.soft.bounce(-0.8);
        }
        let p = &mut *c.pose;
        let (jolt, fans) = (hold(t, 0.75, 0.06, 0.30), hold(t - FANS + 0.25, UNDONE - FANS + 0.35, 0.25, 0.25));
        let fan = osc(t - FANS, 3.4) * fans;
        p.squash = k!(t; 0 1, 0.08 0.93, 0.18 1.09, 0.45 1, 2.1 1, 2.25 0.96, 2.5 1);
        p.at.y = 0.07 * bump(part(0.08, 0.30, t));
        mien::SHY.looking(0.1, 0.9).put(p);
        mien::STARTLED.looking(0.0, 0.6).on(p, jolt);
        // As if nothing had been.
        mien::SHY.looking(-0.95, 0.1).on(p, smooth(1.75, 2.05, t));
        p.face.blush = lerp(0.8, 1.6, smooth(0.6, 1.3, t));
        p.head = vec3(-0.06 * fans, 0.0, 0.05 * fan);
        p.lean.z = 0.03 * fan;
        // (Up to the side: higher, and so short a wing is behind its head.)
        for (w, m) in p.wing.iter_mut().zip([1.0, -1.0]) {
            w.raise = 0.75 * jolt + (1.10 + 0.42 * m * fan) * fans;
            w.swing = 0.25 * fans;
        }
        p.curious = 0.0;
    }
}

/// At a small table: a little lower, its feet before it.
#[optimize(size)]
fn sits(p: &mut Pose, k: f32) {
    p.hips.y -= 0.06 * k;
    p.squash *= 1.0 - 0.06 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
        f.at += vec3(0.04 * m, 0.0, 0.20) * k;
        f.pitch += 0.35 * k;
    }
    p.curious = 0.0;
}

/// Four rows of keys, and the long one. One of them is as orange as its beak.
#[optimize(size)]
fn keys(c: &mut Canvas, fine: f32) {
    let mid = vec2(c.w as f32, c.h as f32) * 0.5;
    for row in 0..3 {
        for i in 0..8 - row % 2 {
            let at = vec2((i as f32 - 3.5 + 0.5 * (row % 2) as f32) * 0.098, (row as f32 - 1.25) * 0.085) * fine;
            let colour = if row == 1 && i == 6 { 0xF58A2C } else { 0xC9AE8C };
            c.shape(mid + at, 0.05 * fine, ink(colour, 1.0), |p| capsule(p, vec2(-0.012, 0.0) * fine, vec2(0.012, 0.0) * fine, 0.026 * fine));
        }
    }
    c.shape(mid + vec2(0.0, 0.135) * fine, 0.3 * fine, ink(0xC9AE8C, 1.0), |p| capsule(p, vec2(-0.17, 0.0) * fine, vec2(0.17, 0.0) * fine, 0.024 * fine));
}

/// Its curl, tied. Its own axes: the origin is in the middle of it.
#[optimize(size)]
fn knot(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: (Mesh, Line) = {
        let line: Vec<Vec3> = (0..=36).map(|i| {
            let a = i as f32 / 36.0 * TAU;
            vec3(a.sin() + 2.0 * (2.0 * a).sin(), a.cos() - 2.0 * (2.0 * a).cos(), -1.3 * (3.0 * a).sin()) * 0.044
        }).collect();
        let m = Mesh::tube(&line, &|_| 0.036, 7, &|t| hex(0xFFF3E6).lerp(hex(0xFFC993), 0.5 - 0.5 * (t * 3.0 * TAU).cos()));
        let l = Line::around(&[&m]);
        (m, l)
    });
    MADE.with(|(m, l)| {
        rig.add(m, place, Paint::SOFT, cam);
        l.draw(rig, place, Vec3::ONE, cam);
    });
}

/// The stick under its plate.
#[optimize(size)]
fn stick(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: (Mesh, Line) = {
        let m = Mesh::tube(&[vec3(0.0, -0.16, 0.0), vec3(0.0, 0.15, 0.0), vec3(0.0, 0.46, 0.0)], &|_| 0.034, 8, &|_| hex(0xD9B184));
        let l = Line::around(&[&m]);
        (m, l)
    });
    MADE.with(|(m, l)| {
        rig.add(m, place, Paint::GENTLE, cam);
        l.draw(rig, place, Vec3::ONE, cam);
    });
}

impl Act for Aide {
    fn name(&self) -> &'static str {
        NAME
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if std::mem::take(&mut self.says) {
            (c.aide.now, c.aide.said, c.aide.at) = (self.state, self.state, c.now.unix);
        }
        // (Whoever leaves in the middle of a step is where he was.)
        let t = c.t;
        let blank = std::mem::replace(c.pose, c.plain);
        // Nobody can see it, or they look for something in its menu: it goes on afterwards.
        if c.world.hush || c.menu {
            return Flow::Done;
        }
        let now = c.aide.now;
        if now == 0 || now != self.state && t >= LEAST {
            return if now == 0 { Flow::Done } else { Flow::Then(Box::new(Aide { had: self.reach, ..Aide::new(now) })) };
        }
        if t >= lasts(self.state) {
            c.aide.now = 0;
            return Flow::Done;
        }
        *c.pose = blank;
        self.t = t;
        self.reach = [Reach::default(); 2];
        // In low spirits all of it is smaller.
        let e = lerp(0.5, 1.0, smooth(0.55, 0.85, c.mood.spirit()));
        match self.state {
            THINKS => self.thinks(c.pose, t),
            RUNS => self.runs(c, t, e),
            WRITES => self.writes(c.pose, t, e),
            TRIES => self.tries(c.pose, t),
            WAITS => self.waits(c.pose, t),
            DONE => self.done(c, t, e),
            STOPPED => self.stops(c.pose, t, e),
            _ => self.fails(c, t),
        }
        let k = smooth(0.0, 0.35, t);
        for (r, h) in self.reach.iter_mut().zip(&self.had).filter(|q| k < 1.0 && q.1.grip > 0.0) {
            let (to, grip) = (if r.grip > 0.0 { *r } else { *h }, lerp(h.grip, r.grip, k));
            *r = Reach { to: h.to.lerp(to.to, k), along: h.along.lerp(to.along, k), out: h.out.lerp(to.out, k), round: lerp(h.round, to.round, k), grip };
        }
        Flow::Stay
    }
    fn busy(&self) -> bool {
        true
    }
    /// Quick is only what is played once. The others may go on for minutes: where hardly anything moves pace.rs takes less by itself.
    fn pace(&self) -> f32 {
        match self.state {
            THINKS => crate::pace::BREATH,
            WAITS if self.t > 0.6 && self.t % CALLS > 2.3 => crate::pace::BREATH,
            _ => crate::pace::USUAL,
        }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        Room::default()
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.there = self.there.min(1.0 - smooth(0.0, 0.25, self.gone));
        self.gone < 0.25 && matches!(self.state, RUNS | WAITS | FAILED)
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.there < 0.04 {
            return;
        }
        // (While it is put away it shrinks where it is.)
        let place = self.place * Affine3A::from_scale(Vec3::splat(if self.gone > 0.0 { self.there } else { 1.0 }));
        match (self.state, &self.board) {
            (RUNS, Some(b)) => {
                desk::table(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(SMALL * self.there), Quat::IDENTITY, vec3(0.0, 0.0, 0.92)), cam);
                b.draw(rig, &place, Side::Drawn("keys", &keys), Side::Bare, cam);
            }
            (WAITS, Some(b)) => {
                stick(rig, &place, cam);
                b.draw(rig, &(place * Affine3A::from_translation(vec3(0.0, 0.34, 0.03))), Side::Words("？", 0.40), Side::Bare, cam);
            }
            (FAILED, _) => {
                let at = rig.hook(Hook::Tuft);
                knot(rig, &(at * Affine3A::from_scale_rotation_translation(Vec3::splat(self.there), Quat::from_rotation_z(0.3), vec3(-0.02, -0.02, 0.05))), cam);
            }
            _ => {}
        }
    }
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.state == RUNS && self.there > 0.05 {
            fx::shade(c, body, cam.at(vec3(0.0, 0.0, 0.92)), vec2(0.92, 0.15) * SMALL * self.there * cam.unit, 0.30 * self.there.min(1.0));
        }
    }
    /// The smoke.
    #[optimize(size)]
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.state != FAILED || self.gone > 0.0 {
            return;
        }
        for i in 0..4 {
            let u = self.t - 0.10 - 0.34 * i as f32;
            let life = part(0.0, 1.9, u);
            if u <= 0.0 || life >= 1.0 {
                continue;
            }
            // Fanned, it drifts away to the other side.
            let blown = ((self.t - FANS).max(0.0).powi(2) * 0.55 + 0.10) * [1.0, -1.0][i % 2];
            let at = vec3(0.05 - blown + 0.07 * (u * 3.0 + i as f32 * PI * 0.8).sin(), 2.02 + 0.34 * u.powf(0.8), 0.1);
            let a = smooth(0.0, 0.12, u) * smooth(1.0, 0.45, life);
            fx::smoke(c, cam.at(at), (0.10 + 0.07 * u) * cam.unit, 1.3 + 1.7 * i as f32, a);
        }
    }
}
