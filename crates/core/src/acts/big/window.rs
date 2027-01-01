//! A cold window, and the duck behind it. It breathes on the glass, and with the tip of its wing it draws a friend into the
//! mist, next to itself. But what is drawn on windows weeps.
//!
//! People may draw, too: the pointer leaves a line in the mist, and as long as they go on the mist stays.
use super::{Set, Take};
use crate::acts::keys::{k, osc, wig};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::{put, tone, Canvas};
use crate::look;
use crate::mesh::Mesh;
use crate::mien;
use crate::mood::Care;
use crate::props::bundle::clay::{frame, moved, pieces};
use crate::props::toys::{self, Pane};
use crate::raster::hex;
use crate::reach::Reach;
use crate::rig::{Cam, Paint, Rig, TILT};
use crate::synth::Sound::{self, *};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::rc::Rc;

/// Seconds of the film. It breathes on the glass. Now watch: two eyes, and a smile! Somebody like itself.
const HAA: f32 = 1.35;
const EYES: [f32; 2] = [3.7, 4.3];
const SMILE: [f32; 2] = [5.0, 6.0];
const PROUD: f32 = 6.3;
/// A drop runs out of an eye. Is it crying? It wipes that away, and leans its head to that other head. There, there.
const WEEPS: f32 = 7.3;
const OH: f32 = 8.5;
const HUG: f32 = 9.9;
const FINE: f32 = 11.5;
/// The mist goes, and the smile goes last. Goodbye!
const BYE: f32 = 13.2;
const END: f32 = 15.2;
/// Seldom: did that one wink just now? So much longer it takes until the mist goes.
const WINKS: [f32; 2] = [12.7, 14.75];
const STARE: f32 = 2.7;
/// All of it is quiet, but for that.
const SCORE: &[(f32, Sound, f32, f32)] = &[(WINKS[0], Ding, 1.4, 0.40), (WINKS[1], Ding, 1.6, 0.40)];

/// The window as it is seen (see `Cam::stage`), x times the side: the middle of its left post, of the bar beside the duck, of
/// its right post; and of the sill, the rail across, and the lintel. The duck stands behind the wide half of it.
const POSTS: [f32; 3] = [-1.08, 0.845, 1.845];
const RAILS: [f32; 3] = [-0.10, 0.60, 2.34];
/// The middle of the mist on the glass that is free, beside its head and no higher than a short wing gets; and how far that
/// goes.
const PANE: Vec2 = vec2(1.26, 1.04);
const MIST: f32 = 0.385;
/// So long people may go on drawing.
const PATIENCE: f32 = 20.0;

#[derive(Default)]
pub struct Window {
    /// The one in the mist will wink.
    winks: bool,
    take: Take,
    set: Set,
    t: f32,
    pane: Pane,
    /// The mist: how far, and how thick.
    r: f32,
    much: f32,
    drop: Option<(Vec2, f32)>,
    blush: f32,
    /// One eye of the other one is shut.
    shut: bool,
    /// Where the pointer was in the pane, seconds since people have drawn something, and for how long it has waited for them.
    finger: Option<Vec2>,
    since: f32,
    waited: f32,
    thanked: bool,
    /// How much it watches them, and where they are.
    watch: f32,
    to: Vec2,
    /// How much of the window is there, and what the wing beside the pane reaches for.
    there: f32,
    reach: [Reach; 2],
    /// Seconds since it was cut short.
    left: Option<f32>,
}

/// The window, looked at from the front, for a duck that draws on its right (1) or on its left (-1).
fn casement(s: f32) -> Rc<Mesh> {
    thread_local!(static MESH: [Rc<Mesh>; 2] = {
        let ([left, bar, right], [sill, rail, lintel]) = (POSTS, RAILS);
        let (tall, low) = ((lintel - sill) * 0.5, (lintel + sill) * 0.5);
        let (wide, mid) = ((right - left) * 0.5, (right + left) * 0.5);
        let plank = |at: Vec2, half: Vec2, deep: f32| timber(half, deep, at);
        let m = pieces(6, &|i| match i {
            0 => plank(vec2(mid, rail), vec2(wide, 0.034), 0.040),
            1 => plank(vec2(bar, low), vec2(0.040, tall), 0.050),
            2 => plank(vec2(left, low), vec2(0.066, tall + 0.05), 0.075),
            3 => plank(vec2(right, low), vec2(0.066, tall + 0.05), 0.075),
            4 => plank(vec2(mid, lintel), vec2(wide + 0.085, 0.070), 0.090),
            _ => plank(vec2(mid, sill), vec2(wide + 0.150, 0.074), 0.130),
        });
        [Rc::new(m.mirrored()), Rc::new(m)]
    });
    MESH.with(|m| m[(s > 0.0) as usize].clone())
}

/// A piece of its wood: soft edges, light where the light falls on it. (Nobody sees its back.)
fn timber(half: Vec2, deep: f32, at: Vec2) -> Mesh {
    const ROUND: usize = 3;
    let soft = 0.6 * half.min_element();
    let (face, edge) = (hex(0xE6B277), hex(0xC08650));
    let (mut pos, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for (inner, z) in [(0.0f32, 0.0f32), (0.0, 0.45), (0.30, 0.82), (1.0, 1.0)] {
        let rim = frame(half - soft * inner, (soft * (1.0 - inner)).max(0.004), ROUND);
        pos.extend(rim.iter().map(|q| q.extend(deep * z)));
        col.extend(rim.iter().map(|_| edge.lerp(face, smooth(0.0, 0.9, inner))));
    }
    let n = 4 * (ROUND as u32 + 1);
    for i in 0..3 * n {
        let next = i - i % n + (i + 1) % n;
        idx.extend([i, next, i + n, next, next + n, i + n]);
    }
    idx.extend((1..n - 1).flat_map(|k| [3 * n, 3 * n + k, 3 * n + k + 1]));
    let mut m = Mesh::new(pos, idx);
    m.col = col;
    moved(m, &Affine3A::from_translation(at.extend(0.0)))
}

/// The spot of the stage behind the glass that is seen there.
fn behind(at: Vec2) -> Vec3 {
    Cam::new(0.0, 0.0, 1.0, TILT).place(vec2(at.x, -at.y), 0.20)
}

/// The eyes and the smile of the other one, from the middle of the pane; the first eye is the one nearer to the duck.
fn eye(i: usize, s: f32) -> Vec2 {
    vec2([-0.112, 0.112][i] * s, 0.104)
}
fn smile(a: f32, s: f32) -> Vec2 {
    let (y, x) = a.to_radians().sin_cos();
    vec2(0.18 * x * s, 0.18 * y + 0.027)
}
/// From here to there; wider when it has been comforted.
const LINE: [f32; 2] = [-153.0, -27.0];
const WIDER: f32 = 20.0;
const PEN: f32 = 0.026;

/// The way of the drop.
fn runs(u: f32, s: f32) -> Vec2 {
    let q = super::way(u, &[
        (0.0, vec3(-0.126, 0.054, 0.0)),
        (0.25, vec3(-0.180, -0.027, 0.0)),
        (0.60, vec3(-0.196, -0.135, 0.0)),
        (1.0, vec3(-0.185, -0.300, 0.0)),
    ]);
    vec2(q.x * s, q.y)
}

impl Window {
    pub fn new(winks: bool) -> Self {
        Window { winks, ..Window::default() }
    }

    /// People draw into the mist, too.
    fn fingers(&mut self, c: &mut Ctx, s: f32) {
        let was = std::mem::replace(&mut self.finger, c.hand.pointer.map(|p| {
            Cam::new(c.spot.x, c.spot.y, c.unit, TILT).stage(p) - vec2(PANE.x * s, PANE.y)
        }));
        self.since += c.dt;
        let (Some(a), Some(b)) = (was, self.finger) else { return };
        let there = |p: Vec2| p.length() < self.r - 0.03;
        if a == b || self.much < 0.5 || !there(a) && !there(b) {
            return;
        }
        self.pane.draw(a, b, PEN);
        self.since = 0.0;
        if !std::mem::replace(&mut self.thanked, true) {
            c.mood.care(Care::Pinch, c.now);
        }
    }

    /// An eye that is open.
    fn open(&mut self, i: usize, s: f32) {
        self.pane.draw(eye(i, s) - Vec2::Y * 0.018, eye(i, s) + Vec2::Y * 0.018, 0.043);
    }
    /// A piece of the smile, from one angle to another.
    fn line(&mut self, from: f32, to: f32, s: f32) {
        let n = ((to - from).abs() / 9.0).ceil();
        let at = |k: f32| smile(lerp(from, to, k / n), s);
        for i in 0..n as usize {
            self.pane.draw(at(i as f32), at(i as f32 + 1.0), PEN);
        }
    }

    /// How large the window is at this moment, from the middle of its sill: it grows, and shrinks away.
    fn size(&self) -> Vec2 {
        let k = self.there * self.left.map_or(1.0, |t| smooth(super::AWAY, 0.0, t));
        vec2(lerp(0.85, 1.0, k), k)
    }

    /// What there is on the glass at this moment.
    fn draw(&mut self, before: f32, s: f32, end: f32) {
        let t = self.t;
        let went = |a: f32| t >= a && before < a;
        for (i, a) in EYES.into_iter().enumerate() {
            if went(a) {
                self.open(i, s);
            }
        }
        let [a, b] = SMILE;
        if t > a && before < b {
            let f = |t: f32| lerp(LINE[0], LINE[1], smooth(a, b, t));
            self.line(f(before), f(t), s);
        }
        // The drop: it stops, and goes on.
        let u = |t: f32| k!(t - WEEPS; 0.4 0, 0.75 0.24, 1.0 0.27, 1.45 0.60, 1.7 0.63, 2.1 1);
        let big = 0.034 * smooth(WEEPS, WEEPS + 0.4, t) * smooth(WEEPS + 2.1, WEEPS + 1.95, t);
        self.drop = (big > 0.001).then(|| (runs(u(t), s) - Vec2::Y * 0.5 * big, big));
        if u(t) > u(before) {
            self.pane.draw(runs(u(before), s), runs(u(t), s), 0.010);
        }
        // Its wing wipes that away, but does no harm to the face.
        let rub = hold(t - HUG - 0.3, 0.9, 0.2, 0.2) * (t - before);
        if rub > 0.0 {
            self.pane.mend(vec2(-0.19 * s, -0.02), 0.13, 0.12 * rub);
            self.pane.mend(vec2(-0.19 * s, -0.24), 0.20, 0.12 * rub);
            self.line(LINE[0], LINE[1], s);
            self.open(0, s);
        }
        self.blush = smooth(HUG + 0.5, HUG + 1.3, t);
        let more = |t: f32| WIDER * smooth(FINE + 0.1, FINE + 0.6, t);
        if more(t) > more(before) {
            self.line(LINE[0], LINE[0] - more(t), s);
            self.line(LINE[1], LINE[1] + more(t), s);
        }
        // Was there something?
        let shut = end > END && WINKS.iter().any(|w| (*w..w + 0.28).contains(&t));
        if shut != self.shut {
            self.shut = shut;
            let e = eye(1, s);
            self.pane.mend(e, 0.10, 1.0);
            if shut {
                self.pane.draw(e + vec2(-0.050, -0.012), e + vec2(0.0, 0.014), 0.017);
                self.pane.draw(e + vec2(0.0, 0.014), e + vec2(0.050, -0.012), 0.017);
            } else {
                self.open(1, s);
            }
        }
        // It dries from its edge.
        let bye = t - (end - END) - BYE;
        self.r = MIST * smooth(HAA + 0.05, HAA + 1.0, t).sqrt() * lerp(1.0, 0.55, smooth(0.2, 1.4, bye));
        self.much = smooth(HAA + 0.05, HAA + 0.6, t) * smooth(1.5, 0.8, bye);
    }
}

impl Act for Window {
    fn name(&self) -> &'static str {
        "window"
    }
    fn room(&self) -> Room {
        // Before it has begun nobody knows on which side.
        let far = |m: f32| if self.take.side == -m { 1.75 } else { 2.20 };
        Room { left: far(-1.0), right: far(1.0), ..Room::default() }
    }
    fn pack(&mut self, dt: f32) -> bool {
        let t = self.left.unwrap_or(0.0) + dt;
        self.left = Some(t);
        t < super::AWAY && self.there > 0.01
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.set.ready(c, &mut self.take, 2.0, 1.25) {
            return Flow::Stay;
        }
        let (_, _, s) = self.take.roll(c);
        let end = END + if self.winks { STARE } else { 0.0 };
        let before = self.t;
        self.fingers(c, s);
        self.t += c.dt * self.take.rate;
        // As long as people draw, the mist does not go.
        let bye = end - END + BYE;
        if self.since < 2.5 && self.t > bye && before <= bye && self.waited < PATIENCE && self.thanked {
            self.t = before;
            self.waited += c.dt;
        }
        let t = self.t;
        self.draw(before, s, end);
        if self.winks {
            c.score(before, t, SCORE);
        }
        self.there = back_out(part(0.02, 0.46, t)) * smooth(end - 0.05, end - 0.40, t);
        let bye = t - bye;
        let p = &mut *c.pose;
        p.curious = smooth(0.4, 0.0, t).max(smooth(1.6, 2.0, bye));

        // It turns to the free glass. Now and then it looks at us.
        let near = smooth(0.15, 0.75, t) * smooth(1.9, 1.2, bye);
        let glass = k!(t; 0.05 0, 0.40 1, 2.45 1, 2.72 0, 3.15 0, 3.42 1, 6.35 1, 6.7 0, 8.42 0, 8.58 1, 9.25 1, 9.50 0, 9.70 0, 9.95 1, 11.1 1, 11.3 0.1, 11.6 1, 12.15 1, 12.45 0);
        // Seldom: what was that? It stares. It looks at us: did you see that?
        let odd = if end > END { k!(t; 12.90 0, 13.02 1, 14.30 1, 14.60 0) } else { 0.0 };
        let glass = glass.max(odd).max(hold(bye - 0.05, 1.5, 0.3, 0.4));
        // Nearer to breathe and to draw, a hop back to see how it looks; to comfort the other one, and back again.
        let steps = [(0.20, -0.08), (3.20, 0.06), (PROUD - 0.05, -0.10), (HUG - 0.15, -0.05), (FINE + 0.02, -0.08), (end - 0.75, 0.0)];
        let mut from = 0.0;
        for (a, to) in steps {
            let u = part(a, a + 0.34, t);
            p.at += vec2((to - from) * smooth(0.0, 1.0, u) * s, 0.09 * bump(u) * (to - from).abs().sqrt());
            p.squash += 0.035 * (bump(u) - hold(t - a - 0.30, 0.24, 0.05, 0.16));
            from = to;
        }
        let wave = hold(bye - 0.05, 1.55, 0.3, 0.35);
        let breathes = hold(t - 0.55, 2.0, 0.3, 0.4);
        p.yaw = s * near * (0.30 + 0.20 * breathes) * (1.0 - 0.75 * wave);
        p.hips.x = 0.02 * s * near;
        p.lean.z = -0.03 * s * near;
        p.head.y = s * near * (0.42 * glass - 0.26 * (1.0 - glass) + 0.10 * wave);
        p.face.look = [0.80 * s * glass * near, 0.12 * glass];
        p.face.smile = 0.5;

        // A deep breath. Haaa.
        let (air, haa) = (smooth(0.75, 1.25, t) * smooth(HAA + 0.5, HAA, t), hold(t - HAA, 1.0, 0.10, 0.22));
        p.breath = air;
        p.head.x += 0.16 * air - 0.05 * haa;
        p.squash += 0.04 * air - 0.05 * haa;
        p.lean.x -= 0.06 * haa;
        p.crane.z += 0.05 * haa;
        p.beak = 0.75 * haa;
        p.cheek = [0.12 * air; 2];
        for e in &mut p.face.eye {
            e.lower -= 0.55 * haa;
        }

        // Now watch!
        let tell = hold(t - 2.66, 0.6, 0.12, 0.2);
        p.head.x += 0.07 * tell * osc(t - 2.66, 1.7);
        p.face.smile += 0.5 * tell;
        p.crane.y += 0.03 * tell;

        // Its wing is short. So all of it goes to the bar for that, but for its head: that stays behind its own half of the
        // window, or there would be two faces in one.
        let work = smooth(3.24, 3.52, t) * smooth(SMILE[1] + 0.30, SMILE[1] + 0.06, t);
        let wipe = hold(t - HUG + 0.10, 1.45, 0.30, 0.28);
        let there = smooth(3.10, 3.45, t).min(smooth(SMILE[1] + 0.40, SMILE[1] + 0.06, t)).max(hold(t - HUG + 0.20, 1.60, 0.30, 0.35));
        p.hips.x += 0.12 * s * there;
        p.lean.z += 0.10 * s * there;
        p.crane.x -= 0.08 * s * there;

        // Tock. Tock. The tip of its wing draws back a little before every one.
        let mut at = eye(0, s).lerp(eye(1, s), smooth(EYES[0] + 0.16, EYES[1] - 0.14, t)) + vec2(-0.05 * s, -0.10);
        for (i, a) in EYES.into_iter().enumerate() {
            at = at.lerp(eye(i, s), k!(t - a; -0.34 0, -0.14 -0.4, 0 1, 0.10 0.95, 0.28 0));
            p.squash -= 0.03 * bump(part(-0.06, 0.16, t - a));
        }
        // And a long line, with the whole duck.
        let [a, b] = SMILE;
        let on = smooth(a, b, t);
        at = at.lerp(smile(lerp(LINE[0], LINE[1], on), s), smooth(a - 0.4, a - 0.05, t));
        let draws = hold(t - a + 0.2, b - a + 0.35, 0.2, 0.2);
        p.hips.x += 0.05 * s * (on - 0.3) * draws;
        p.lean.z += 0.08 * (0.5 - on) * s * draws;
        p.tail.x += wig(t, 4.0, a, b) * 0.6;
        for e in &mut p.face.eye {
            e.lower -= 0.30 * work;
        }
        p.face.smile = lerp(p.face.smile, 0.25, work);

        // Isn't it beautiful? It has no idea what is going on behind it.
        let proud = hold(t - PROUD - 0.2, OH - PROUD - 0.3, 0.25, 0.06);
        p.squash += 0.03 * proud;
        p.crane.y += 0.03 * proud;
        p.head.z += 0.10 * s * proud;
        p.face.smile += 0.5 * proud;
        p.face.blush += 0.3 * proud;
        p.tail.x += wig(t, 4.5, PROUD + 0.3, PROUD + 1.2) * 0.8;
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise += 0.22 * proud + 0.10 * wig(t, 4.5, PROUD + 0.3 + 0.03 * i as f32, PROUD + 1.2);
        }

        // Oh! It follows the drop with its eyes. It looks at us: what now?
        let sees = hold(t - OH, 0.85, 0.07, 0.15);
        mien::SURPRISED.strong(0.8).under(p, sees);
        p.face.look[1] -= 0.75 * sees * smooth(OH, OH + 0.7, t);
        p.head.x -= 0.10 * sees * smooth(OH, OH + 0.7, t);
        let sad = hold(t - OH - 0.7, HUG - OH - 0.4, 0.2, 0.3);
        mien::WRONGED.strong(0.8).looking(0.0, 0.0).under(p, sad);
        p.head.z += 0.13 * s * sad;

        // It wipes the drop away, twice from top to bottom, and then leans its head to the other one.
        let hug = hold(t - HUG, FINE - HUG, 0.35, 0.3);
        let leans = hold(t - HUG - 0.95, FINE - HUG - 0.85, 0.35, 0.3);
        let down = k!(t - HUG; 0.20 0.05, 0.60 0.85, 0.82 0.10, 1.20 0.80);
        at = at.lerp(runs(down, s) + vec2(0.02 * s, 0.0), smooth(HUG - 0.6, HUG - 0.2, t));
        p.lean.z -= 0.03 * s * leans;
        p.head.z -= 0.13 * s * leans;
        p.crane.y += 0.02 * osc(t - HUG - 0.3, 1.6) * hold(t - HUG - 0.3, 1.0, 0.15, 0.2);
        p.face.blush += 0.8 * hold(t - HUG - 0.3, 3.0, 0.4, 1.0);
        p.face.smile += 0.3 * hug;
        p.tail.x += wig(t, 3.0, HUG + 0.4, HUG + 1.3) * 0.5;

        // It is all right again; and they look at us, both of them.
        let fine = hold(t - FINE - 0.35, 60.0, 0.2, 0.1) * smooth(1.8, 1.4, bye);
        p.face.smile += 0.6 * fine * (1.0 - odd);
        p.squash += 0.03 * bump(part(FINE + 0.4, FINE + 0.8, t));
        p.head.z -= 0.09 * s * hold(t - 12.3, 60.0, 0.25, 0.1) * smooth(0.3, 0.0, bye) * (1.0 - odd);
        let wide = if end > END { hold(t - 12.95, 2.4, 0.05, 0.4) } else { 0.0 };
        mien::SURPRISED.shut().under(p, wide);
        p.crane.x += 0.05 * s * odd;
        p.beak += 0.10 * hold(t - 12.98, 0.5, 0.05, 0.3) * wide;

        // When its eyes laugh.
        for (a, len) in [(PROUD + 0.45, 1.1), (HUG + 1.0, 0.7), (12.45, if end > END { 0.42 } else { 0.7 })] {
            for e in &mut p.face.eye {
                e.lower -= 1.74 * hold(t - a, len, 0.12, 0.12);
            }
        }

        // Goodbye.
        p.wing[(s > 0.0) as usize].raise += (2.0 + 0.4 * osc(bye - 0.3, 2.6)) * wave;
        p.lean.z += 0.05 * s * wave;
        p.life *= smooth(0.3, 0.0, sees.max(work).max(wide));

        // People draw something: how interesting!
        if let Some(q) = self.finger {
            self.to = q;
        }
        let busy = work.max(haa).max(hug);
        glide(&mut self.watch, (self.since < 1.3 && self.thanked) as u8 as f32 * (1.0 - busy), 0.10, c.dt);
        let look = [0.85 * s, (0.25 + 2.0 * self.to.y).clamp(-0.8, 0.9)];
        for (a, b) in p.face.look.iter_mut().zip(look) {
            *a = lerp(*a, b, self.watch);
        }
        p.head.y = lerp(p.head.y, s * (0.40 + 0.5 * self.to.x * s), self.watch);
        p.head.x += 0.35 * self.to.y * self.watch;
        p.face.smile = lerp(p.face.smile, 0.8, self.watch);

        // The wing on that side goes behind the bar to where it draws.
        let (i, grip) = ((s < 0.0) as usize, work.max(wipe));
        p.wing[i].raise += 0.9 * grip;
        let from = Rig::place(p, look::SHOULDER * vec3(s, 1.0, 1.0));
        let to = behind(vec2(PANE.x * s, PANE.y) + at);
        self.reach = Default::default();
        self.reach[i] = Reach { to, along: ((to - from).normalize_or(Vec3::Y) + Vec3::Y * 0.25).normalize(), out: vec3(0.2 * s, 0.1, 1.0).normalize(), round: 0.0, grip };
        if t > end { self.set.over(c) } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let k = self.size();
        if k.y > 0.01 {
            // It stands before the duck, but as large as if it was beside it.
            let mut cam = *cam;
            cam.near += 1.4;
            let sill = vec3(0.0, RAILS[0], 0.0);
            let grown = Affine3A::from_translation(sill) * Affine3A::from_scale(k.extend(1.0)) * Affine3A::from_translation(-sill);
            rig.add(&casement(self.take.side), &grown, Paint::SATIN, &cam);
        }
    }
    /// A picture that people take of it shows the mist, too, and the other one in that: not an empty frame.
    fn glazed(&self) -> bool {
        true
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let gone = self.left.map_or(1.0, |t| smooth(super::AWAY, 0.0, t));
        let (much, s, u, k) = (self.much * gone, self.take.side, cam.unit, self.size());
        let at = |x: f32, y: f32| vec2(cam.x + x * s * u, cam.y - y * u);
        if k.y > 0.0 {
            // There is glass in it: a touch of blue between its posts, and light across the corners that are free.
            let high = RAILS[0] + (RAILS[2] - RAILS[0]) * k.y;
            let (a, b) = (at(POSTS[0] * k.x, high), at(POSTS[2] * k.x, RAILS[0]));
            let (lo, hi) = (a.min(b).max(Vec2::ZERO), a.max(b).max(Vec2::ZERO));
            let part = [lo.x as usize, lo.y as usize, (hi.x as usize).min(c.w), (hi.y as usize).min(c.h)];
            let (w, px) = (c.w, c.on(part));
            for y in part[1]..part[3] {
                px[y * w + part[0]..y * w + part[2]].iter_mut().for_each(|p| put(p, tone(0xCFE4F4) * 0.10));
            }
            let there = smooth(0.7, 1.0, k.y);
            for (x, y, long) in [(-0.88, 2.10, 0.24), (-0.82, 1.97, 0.36), (1.08, 2.12, 0.20), (1.12, 2.00, 0.34)] {
                let (half, dir) = (0.5 * long * u, vec2(0.72 * s, -0.694));
                c.wash(at(x * k.x, RAILS[0] + (y - RAILS[0]) * k.y), half + 0.04 * u, |p| {
                    let (a, b) = (p.dot(dir), p.perp_dot(dir));
                    let d = (b.abs() - 0.022 * u).max(a.abs() - half);
                    (0xE6F3FD, 0.55 * there * (0.5 - d).clamp(0.0, 1.0) * smooth(half, 0.4 * half, a.abs()))
                });
            }
        }
        if much > 0.01 {
            toys::mist(c, at(PANE.x, PANE.y), cam.unit, &self.pane, self.r, much, self.drop, self.blush);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::rig::Hook;
    use crate::util::Now;

    /// Plays the film with the free glass on that side: there is no room for it on the other one. `each` sees every second
    /// picture; how many seconds it has gone on, and where the middle of the mist is in the picture.
    fn film(side: f32, size: u8, mut each: impl FnMut(f32, &mut Pet, Vec2)) {
        let noon = Now { unix: 1.8e9, hour: 12, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(7, noon);
        p.memory.born = noon.unix - 1e6;
        p.settings.size = size;
        p.begin();
        p.tick(0.1, noon);
        let (a, far) = (p.areas[0], 1.2 * p.unit());
        p.spot.x = if side > 0.0 { a.x + far } else { a.x + a.w - far };
        p.home = p.spot;
        p.play(Box::new(Window::new(false)), 0.0);
        for i in 1.. {
            p.tick(1.0 / 60.0, noon.later(0.1 + i as f64 / 60.0));
            if p.doing() != "window" {
                break;
            }
            if i % 2 == 0 {
                let mid = p.spot + vec2(PANE.x * side, -PANE.y) * p.unit();
                let f = p.frame();
                let mid = mid - vec2(f.x as f32, f.y as f32);
                each(i as f32 / 60.0, &mut p, mid);
            }
        }
    }

    /// The tip of its wing gets to every spot it draws on. Its own face stays beside that other one: there is never an eye
    /// or a beak behind the mist.
    #[test]
    fn it_draws_beside_its_own_face() {
        for (side, size) in [(1.0, 1), (-1.0, 2)] {
            let (i, tip) = if side > 0.0 { (0, Hook::WingL) } else { (1, Hook::WingR) };
            let (mut draws, mut off, mut behind) = (0, (0.0, 0.0), (0, 0.0));
            film(side, size, |t, p, mid| {
                let (r, cam, u) = (p.rig.reach[i], Cam::new(0.0, 0.0, 1.0, TILT), p.unit());
                if r.grip > 0.99 {
                    let far = cam.at(r.to).distance(cam.at(p.rig.hook(tip).translation.into()));
                    (draws, off) = (draws + 1, if far > off.0 { (far, t) } else { off });
                }
                let body = p.frame().body;
                // (As long as the mist is there.)
                let misty = (HAA + 1.0..BYE).contains(&t);
                let own = body.px.iter().enumerate().filter(|(i, c)| {
                    let near = vec2((i % body.w) as f32, (i / body.w) as f32).distance(mid) < 0.95 * MIST * u;
                    misty && near && c[3] > 128 && (c[0] < 120 || c[0] as i32 - c[2] as i32 > 130)
                });
                let own = own.count();
                behind = if own > behind.0 { (own, t) } else { behind };
            });
            assert_eq!(behind, (0, 0.0), "on the side {side}: so many pixels of its own face are behind the mist, and when");
            assert!(draws > 60, "on the side {side} its wing is on the glass in {draws} pictures");
            assert!(off.0 < 0.12, "on the side {side} it is {} away from its line after {} s", off.0, off.1);
        }
    }

    /// It stands behind a window, whatever is behind that: around the mist there is wood on all four sides, neither as light
    /// as paper nor as dark as the night, and it goes on before the belly of the duck. None of it is cut off.
    #[test]
    fn one_sees_a_window() {
        for (side, size) in [(1.0, 0), (-1.0, 2)] {
            let mut seen = false;
            film(side, size, |t, p, mid| {
                if t < PROUD + 0.6 || std::mem::replace(&mut seen, true) {
                    return;
                }
                let (u, belly) = (p.unit(), mid - vec2(PANE.x * side, -PANE.y) * p.unit());
                let body = p.frame().body;
                let (w, h) = (body.w, body.h);
                let wood = |q: Vec2| {
                    let [r, g, b, a] = body.px[q.y as usize * w + q.x as usize].map(|v| v as i32);
                    let light = (3 * r + 6 * g + b) / 10;
                    a > 250 && (60..150).contains(&(r - b)) && (90..215).contains(&light)
                };
                let ways = [(mid, Vec2::X), (mid, -Vec2::X), (mid, Vec2::Y), (mid, -Vec2::Y), (belly - vec2(0.0, 0.3) * u, -Vec2::Y)];
                for (from, way) in ways {
                    let far = (1..(1.4 * u) as i32).map(|i| from + way * i as f32).take_while(|q| q.cmpge(Vec2::ZERO).all() && q.x < w as f32 && q.y < h as f32);
                    assert!(far.into_iter().any(wood), "on the side {side}, from {from} {way}: no wood");
                }
                let edge = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1]));
                assert!(edge.into_iter().all(|i| body.px[i][3] == 0), "on the side {side} it is cut off");
            });
            assert!(seen);
        }
    }

    /// People take a picture of it while it is proud of what it has drawn: that is in the picture, too.
    #[test]
    fn its_picture_shows_what_it_has_drawn() {
        for side in [1.0, -1.0] {
            let mut lines = None;
            film(side, 1, |t, p, _| {
                if t > PROUD + 0.6 && lines.is_none() {
                    // Where it has drawn one looks out into the dusk.
                    lines = Some(p.portrait(1.0).px.iter().filter(|p| p[3] > 100 && p[0] < 130 && p[2] > p[0] + 20).count());
                }
            });
            assert!(lines > Some(1000), "on the side {side} there are {lines:?} pixels of it");
        }
    }
}
