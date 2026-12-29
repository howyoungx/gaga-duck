//! It reads a picture book about an owl until its eyes fall shut. The owl's stay open.
//! Now and then there is more to see in them: the owl knows that nobody looks but us.
use super::{between, fetch, held, near, shifted, sit, Take, Things, FETCH};
use crate::acts::keys::{k, osc, wings};
use crate::acts::{together, Act, Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::props::toys;
use crate::rig::{Cam, Hook, Part, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// The book sinks onto its face; falls off; turns out to be upside down; is put away.
const SLEEP: f32 = 8.2;
const WAKE: f32 = 12.4;
const FLIP: f32 = 15.4;
const AWAY: f32 = 16.9;
const END: f32 = 18.5;
/// Seldom the owl on its face wakes up while the duck sleeps: from here on, for as long as one of the duck's breaths.
const OWL: f32 = 10.35;
const BREATH: f32 = 2.7;
/// What is heard then: its eyes, there and there; and a good evening, as owls say it.
const OWLS: &[(f32, Sound, f32, f32)] = &[(0.22, Tick, 1.6, 0.60), (0.58, Tick, 1.1, 0.60), (1.10, Tick, 1.3, 0.60), (1.94, Hum, 0.55, 1.0)];
/// It turns a page.
const PAGES: [f32; 2] = [2.9, 4.2];
const PAGE: f32 = 0.55;
/// What is heard (`Ctx::score`): it sits down; pages; the book on its face; that falls off, and wakes it; is turned round.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.45, Pop, 1.3, 0.40), (1.50, Thud, 1.15, 0.55), (PAGES[0] + 0.08, Rustle, 1.7, 0.90), (PAGES[1] + 0.08, Rustle, 1.55, 0.90),
    (SLEEP + 0.50, Rustle, 1.1, 0.60), (WAKE + 0.12, Surprise, 1.25, 0.50), (WAKE + 0.32, Thud, 1.4, 0.70), (FLIP + 0.10, Rustle, 1.35, 0.85),
    (FLIP + 0.45, Chuckle, 1.05, 0.65),
];

#[derive(Default)]
pub struct Book {
    take: Take,
    t: f32,
    /// So much longer the duck sleeps, because the owl is awake; for how long that has been so by now.
    late: f32,
    owl: f32,
    /// Where on the line its eyes are, -1 to 1.
    gaze: f32,
    head: f32,
    /// The book is there.
    out: bool,
    /// How often they have read in it together: that has left its marks (`toys::book`).
    times: u32,
    things: Things,
}

/// Eyes run along a line of print in small jumps, and quickly back. From our right to our left: that is its left to right.
fn line(t: f32, len: f32) -> f32 {
    let u = (t / len).fract() * 5.0;
    if u < 4.0 { 0.8 - 0.53 * u.floor() } else { 0.8 }
}

/// How far its covers are folded back (see `toys::book`). It opens while the duck comes round with it, and shuts as that
/// turns away again: so we never look at nothing but its spine.
fn open(t: f32) -> f32 {
    k!(t; 0.80 1.40, 1.40 0.32, 8.2 0.32, 8.7 0.36, 12.3 0.36, 12.7 0.30, 16.9 0.32, 17.55 1.40)
}
/// As far as that they are when it lies in its lap, or on its face.
const LIES: f32 = 0.36;

/// Puts the book in front of its feet, so near that it leans on them: whatever they do, they stay behind it. `open`: see
/// there.
#[optimize(size)]
fn before(rig: &Rig, place: Affine3A, open: f32, cam: &Cam) -> Affine3A {
    let into = place.inverse();
    let us = into.transform_vector3(Vec3::Z);
    // (While it turns away with the book we come to look at the edge of that: there it hides nothing, and no way towards us would be long
    // enough.)
    let wall = smooth(0.15, 0.60, us.z / us.length());
    let half = vec2(toys::BOOK.x * open.cos(), toys::BOOK.y);
    let by = [Part::FootL, Part::FootR].into_iter().flat_map(|f| rig.now(f, cam)).map(|toe| {
        let q = into.transform_point3(toe);
        // Its pages are behind the covers, and those are folded back. What is beside the book is not in its way; but it does not
        // jump when a toe comes near. (At the top an ear sticks out.)
        let deep = q.z + 0.07 + q.x.abs().min(half.x) * open.tan();
        let beside = (q.x.abs() - half.x).max(q.y - half.y - 0.15).max(-half.y - q.y).max(0.0);
        deep / us.z.max(0.4 * us.length()) - 1.5 * beside
    }).fold(0.0, f32::max);
    Affine3A::from_translation(Vec3::Z * by * wall) * place
}

impl Book {
    pub fn new(owl: bool) -> Self {
        Book { late: if owl { BREATH } else { 0.0 }, ..Book::default() }
    }
    /// Where the owl looks, and how far its eyes are shut. Has it gone to sleep? Nobody there; nobody there. Good evening.
    fn owl(&self) -> (f32, [f32; 2]) {
        let u = self.owl;
        let blink = hold(u - 0.20, 0.26, 0.07, 0.08);
        let wink = hold(u - 1.92, 0.52, 0.08, 0.10);
        let left = self.take.side < 0.0;
        (self.take.side * k!(u; 0.55 0, 0.68 -1, 1.06 -1, 1.22 1, 1.58 1, 1.72 0), if left { [blink, blink.max(wink)] } else { [blink.max(wink), blink] })
    }
}

impl Act for Book {
    fn name(&self) -> &'static str {
        "book"
    }
    fn pace(&self) -> f32 {
        if self.t > SLEEP + 1.0 && self.t < WAKE - 0.6 { 20.0 } else { 30.0 }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let (now, before, s) = self.take.roll(c);
        // While the owl looks about, the film waits.
        let film = |t: f32| if t < OWL { t } else { (t - self.late).max(OWL) };
        let (t, before) = (film(now), film(before));
        (self.t, self.owl) = (t, if self.late > 0.0 { now - OWL } else { -1.0 });
        let at = |x: f32| t >= x && before < x;
        let p = &mut *c.pose;
        p.curious = smooth(0.4, 0.0, t).max(smooth(END - 0.4, END, t));

        // Out of nowhere, a book. And in the end back there.
        self.times = together::find("read").map_or(0, |k| c.memory.deeds[k].times);
        self.out = fetch(p, if t < AWAY { t } else { AWAY + 0.40 + FETCH - t }, s);
        sit(p, k!(t; 1.05 0, 1.2 -0.08, 1.55 1, 16.95 1, 17.4 0));
        let asleep = smooth(SLEEP + 0.45, SLEEP + 0.9, t) * smooth(WAKE + 0.16, WAKE + 0.10, t);
        let grip = smooth(0.40, 0.55, t) * (1.0 - asleep) * smooth(AWAY + 1.10, AWAY + 0.95, t);
        // Up to its face with it.
        let lift = smooth(SLEEP - 0.1, SLEEP + 0.4, t) * smooth(SLEEP + 0.8, SLEEP + 0.5, t);
        for w in &mut p.wing {
            w.raise += (-0.45 + 0.15 * lift) * grip + 0.10 * asleep;
            w.swing += (1.15 + 0.85 * lift) * grip;
        }

        // Reading: the eyes run, the head goes along a little, now and then a nod.
        let reads = smooth(1.7, 2.0, t) * smooth(5.95, 5.8, t);
        let pretends = smooth(WAKE + 1.05, WAKE + 1.15, t) * smooth(FLIP - 0.55, FLIP - 0.6, t);
        let turning: f32 = PAGES.iter().map(|&a| hold(t - a, PAGE, 0.2, 0.25)).sum();
        let mut to = if pretends > 0.5 { line(t, 0.62) } else { line(t - 1.8, 1.15) };
        for a in PAGES {
            if (a..a + PAGE).contains(&t) {
                to = -0.9 + 1.8 * part(a, a + PAGE, t);
            }
        }
        glide(&mut self.gaze, to * reads.max(pretends), 0.02, t - before);
        let down = smooth(1.55, 1.9, t) * smooth(SLEEP + 0.5, SLEEP + 0.1, t);
        let again = smooth(WAKE + 0.95, WAKE + 1.05, t) * smooth(FLIP + 0.42, FLIP + 0.32, t);
        // Did you see that? (From the book to us, and back.)
        let us = hold(t - 5.05, 0.75, 0.06, 0.06) + hold(t - WAKE - 1.95, 0.45, 0.05, 0.05);
        let low = down.max(again) * (1.0 - us);
        p.face.look = [self.gaze, -low];
        // The head makes way for a page.
        p.head.x -= 0.22 * low * (1.0 - turning) - 0.04 * turning;
        glide(&mut self.head, self.gaze, 0.07, t - before);
        p.head.y += 0.13 * self.head;
        p.lean.x -= 0.04 * low;
        p.wing[1].swing += 0.45 * turning;
        p.wing[1].raise -= 0.25 * turning;
        for a in [3.55, WAKE + 1.35, WAKE + 1.65] {
            // Quite so.
            p.head.x -= 0.13 * hold(t - a, 0.32, 0.12, 0.18);
        }
        p.face.smile = 0.25 + 0.3 * reads.max(pretends);

        // Now it gets exciting.
        let oh = hold(t - PAGES[1] - PAGE + 0.05, 1.45, 0.07, 0.4);
        p.beak = 0.22 * oh;
        p.crane += vec3(0.0, 0.03, 0.03) * oh;
        p.squash += 0.03 * oh;
        for e in &mut p.face.eye {
            e.size += 0.08 * oh;
        }

        // The lids get heavy, the head nods off, comes up with a jerk, and off again.
        doze_off(p, t);
        let back = smooth(SLEEP + 0.1, SLEEP + 0.75, t) * smooth(WAKE + 0.2, WAKE + 0.08, t);
        p.head.x += 0.10 * back;
        p.lean.x += 0.05 * back;
        if (SLEEP..WAKE + 0.12).contains(&t) {
            let b = ((now - SLEEP - 0.8) / BREATH * TAU).sin() * asleep;
            p.squash += 0.018 * b;
            p.breath = 0.5 + 0.5 * b;
            p.head.x += 0.025 * b;
            p.beak = 0.07 * (1.0 - b) * asleep;
            p.life *= 1.0 - asleep;
            wings(p, p.wing[0].raise + 0.03 * b, p.wing[0].swing);
            for f in &mut p.foot {
                f.yaw += 0.22 * asleep;
            }
        }
        for a in [SLEEP + 1.5, SLEEP + 2.9] {
            if at(a) {
                c.fx.pop(Bit::Zed, near(c.pose, Node::Head, vec3(0.50, 0.30, 0.0)), c.rng);
            }
        }

        // The book falls off: awake at once. What? Me? I was reading.
        let p = &mut *c.pose;
        let u = t - WAKE;
        if u > 0.1 {
            let start = k!(u; 0.1 0, 0.2 1, 0.42 0);
            p.at.y += 0.07 * start;
            p.squash += 0.09 * start - 0.05 * k!(u; 0.36 0, 0.44 1, 0.7 0);
            wings(p, p.wing[0].raise + 0.25 * start, p.wing[0].swing);
            for f in &mut p.foot {
                f.pitch += 0.35 * start;
            }
            let caught = hold(u - 0.1, 1.0, 0.03, 0.12);
            for e in &mut p.face.eye {
                e.size += 0.09 * caught;
            }
            p.beak = p.beak.max(0.15 * hold(u - 0.1, 0.4, 0.03, 0.2));
            p.life *= 1.0 - caught;
            p.face.blush = 0.7 + 0.7 * smooth(0.3, 0.9, u) * smooth(AWAY + 0.6 - WAKE, AWAY - WAKE, u);
        }
        // Hm. The owl stands on its head. Quick! Nobody has seen that.
        let found = hold(t - FLIP + 0.6, 0.95, 0.05, 0.1);
        for e in &mut p.face.eye {
            e.size += 0.08 * found;
        }
        p.crane.y += 0.02 * found;
        let innocent = hold(t - FLIP - 0.35, AWAY - FLIP - 0.25, 0.12, 0.25);
        p.head += vec3(0.14 + 0.03 * osc(t, 1.4), -0.34 * s, 0.08 * s * osc(t, 0.7)) * innocent;
        p.face.look[0] += -0.8 * s * innocent;
        p.face.look[1] += 0.8 * innocent;

        c.score(before, t, SCORE);
        if self.late > 0.0 {
            c.score(self.owl - c.dt * self.take.rate, self.owl, OWLS);
        }
        if at(1.5) {
            c.soft.bounce(-1.2);
            c.soft.kick(Node::Belly, vec3(0.0, -0.6, 0.0));
        }
        if at(SLEEP + 0.5) {
            c.soft.kick(Node::Head, vec3(0.0, 0.0, -0.5));
        }
        if at(WAKE + 0.12) {
            c.soft.bounce(1.4);
        }
        if at(FLIP + 0.3) {
            c.soft.bounce(-0.5);
        }
        if t > END { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let t = self.t;
        if !self.out {
            return;
        }
        // In its lap, the top towards us, so that it can look in, and the pages show above when they are turned. As long as
        // its covers point at the belly, the book is held out so far that there is room for them.
        let open = open(t);
        let (face, beak) = (rig.hook(Hook::Face), rig.hook(Hook::Beak));
        let lap = shifted(held(rig, vec3(0.0, 0.0, 0.48 + toys::BOOK.x * (open.sin() - LIES.sin()).max(0.0))), Vec3::ZERO, Quat::from_rotation_x(0.5));
        let lap = before(rig, lap, open, cam);
        // Its nose is in the book, but the beak does not go through it.
        let tip = lap.inverse().transform_point3(beak.translation.into());
        let lap = shifted(lap, vec3(0.0, 0.0, (tip.z + 0.12).max(0.0) * smooth(toys::BOOK.y + 0.25, toys::BOOK.y + 0.05, tip.y)), Quat::IDENTITY);
        // On its face like a roof: the lower edge on the beak.
        let up = face.inverse().transform_point3(beak.translation.into()).y + 0.055 + toys::BOOK.y;
        let breath = ((t + self.owl.clamp(0.0, self.late) - SLEEP - 1.0) / BREATH * TAU).sin();
        let slip = smooth(WAKE - 0.7, WAKE - 0.3, t) + 0.5 * smooth(WAKE - 0.3, WAKE, t);
        let roof = shifted(face, vec3(0.0, up, 0.095 + 0.006 * breath), Quat::from_rotation_z(0.16 * slip * self.take.side) * Quat::from_rotation_x(-0.04));
        let (rise, fall) = (smooth(SLEEP - 0.05, SLEEP + 0.5, t), part(WAKE - 0.05, WAKE + 0.32, t));
        let (on, away) = (rise * (1.0 - fall * fall), bump(rise) * 0.30 + bump(fall) * 0.22);
        let mut place = between(&lap, &roof, on);
        place.translation.z += away;
        // It turns over while it falls, and is turned back later.
        let round = PI * self.take.side * (smooth(0.0, 1.0, fall) + back_out(part(FLIP, FLIP + 0.38, t)));
        place = shifted(place, Vec3::ZERO, Quat::from_rotation_z(round));
        let place = self.things.put(0, before(rig, place, open, cam));
        let (look, shut) = self.owl();
        toys::book(rig, &place, [open, 0.0], vec2(look, 0.0), shut, self.times, cam);
        for a in PAGES {
            let u = part(a, a + PAGE, t);
            if u > 0.0 && u < 1.0 {
                toys::page(rig, &place, open, smooth(0.0, 1.0, u), cam);
            }
        }
    }
}

#[optimize(size)]
fn doze_off(p: &mut crate::pose::Pose, t: f32) {
    let z = k!(t; 5.9 0, 6.5 0.72, 6.72 0.72, 6.84 0.2, 7.6 0.92, 7.78 0.92, 7.9 0.45, 8.3 1);
    let sink = k!(t; 6 0, 6.72 1, 6.86 0.1, 7 0.2, 7.78 1.35, 7.92 0.2, 8.3 0.3, 8.7 0);
    if t > 5.9 && t < WAKE + 0.1 {
        // It tries hard to keep them open.
        let [x, y] = p.face.look;
        mien::drowsy(lerp(0.65 * z, 1.0, smooth(SLEEP + 0.1, SLEEP + 0.4, t))).looking(x, y).on(p, smooth(5.9, 6.2, t));
    }
    p.head.x -= 0.17 * sink;
    p.crane.y -= 0.03 * sink;
    p.squash -= 0.02 * sink;
    // Nothing of its own eyes sticks out from under the book.
    let under = smooth(SLEEP + 0.2, SLEEP + 0.5, t) * smooth(WAKE + 0.1, WAKE + 0.05, t);
    p.face.cross = 2.5 * under;
    for e in &mut p.face.eye {
        e.size -= 0.45 * under;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::util::Now;
    use std::rc::Rc;

    /// The book leans on its feet: they stick out to the left and the right of it, and never through it, when it sits down
    /// with the book, nods over it, turns a page or falls asleep, when the book falls back into its lap and is turned round, and
    /// when it gets up. The owl wakes up in one of them.
    #[test]
    fn no_toe_comes_through_the_book() {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut bad = vec![];
        for (side, owl) in [(1.0, false), (-1.0, true)] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Book { take: Take { side, rate: 1.0 }, ..Book::new(owl) }), 0.0);
            let mut beside = 0;
            for i in 1..=(25.0 * (END + if owl { BREATH } else { 0.0 })) as i32 {
                let t = i as f32 / 25.0;
                p.tick(1.0 / 25.0, now.later(t as f64));
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let feet = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::FootL as u8 || mat == Part::FootR as u8) as u8 as f32; 3]);
                p.rig.veil(&Rc::from([0u32; 0]));
                let book = p.rig.fronts(w, h, |_, _, _| [1.0; 3]);
                // (On the edges of the covers a pixel shows a little of both.)
                let through = book.iter().zip(&feet).filter(|(b, f)| b[0] > 250 && f[0] > 128).count();
                if through > 8 {
                    bad.push((side, t, through));
                }
                if (3.0..5.8).contains(&t) {
                    beside = feet.iter().filter(|f| f[0] > 128).count();
                    assert!(beside > 400, "{beside} pixels of its feet are to be seen, {t:.2} s");
                }
            }
            assert!(beside > 0);
        }
        assert!(bad.is_empty(), "{} pictures with toes in front of the book, such as {:?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
    }

    /// While it opens the book, and when it shuts it again, the covers are before its belly: of all that would be seen of
    /// them without the duck, the skin hides next to nothing.
    #[test]
    fn the_belly_does_not_swallow_the_book() {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };
        for side in [1.0, -1.0] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Book { take: Take { side, rate: 1.0 }, ..Book::default() }), 0.0);
            for i in 1..=(30.0 * AWAY) as i32 + 15 {
                let t = i as f32 / 30.0;
                p.tick(1.0 / 30.0, now.later(t as f64));
                if !(1.0..1.7).contains(&t) && t < AWAY {
                    continue;
                }
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let skin = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::Skin as u8) as u8 as f32; 3]);
                p.rig.veil(&Rc::from([0u32; 0]));
                let book = p.rig.fronts(w, h, |_, _, _| [1.0; 3]);
                let all = book.iter().filter(|q| q[0] > 128).count();
                let hidden = book.iter().zip(&skin).filter(|(b, s)| b[0] > 128 && s[0] > 128).count();
                assert!(all > 500 && hidden * 30 < all, "{hidden} of the {all} pixels of the book are in the belly, {t:.2} s");
            }
        }
    }

    /// While the duck turns about with it, on the way out and on the way back, there is a moment at which we look at its edge. In none of
    /// all the pictures that could be taken then is the book larger than it is while it lies open before us.
    #[test]
    fn it_does_not_grow_when_it_is_put_away() {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };
        for side in [1.0, -1.0] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Book { take: Take { side, rate: 1.0 }, ..Book::default() }), 0.0);
            let (mut t, mut open, mut most) = (0.0, 0, (0, 0.0));
            while t < AWAY + 1.1 {
                let turns = (0.5..1.2).contains(&t) || t > AWAY + 0.3;
                let dt = if turns { 1.0 / 400.0 } else { 1.0 / 30.0 };
                t += dt;
                p.tick(dt, now.later(t as f64));
                let lies = (3.0..3.1).contains(&t);
                if !turns && !lies {
                    continue;
                }
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                p.rig.veil(&Rc::from([0u32; 0]));
                let book = p.rig.fronts(w, h, |_, _, _| [1.0; 3]).iter().filter(|q| q[0] > 128).count();
                if lies {
                    open = book;
                } else if book > most.0 {
                    most = (book, t);
                }
            }
            assert!(open > 500 && most.0 > open / 3, "it is to be seen: {open} pixels, {} at the most while the duck turns", most.0);
            assert!(most.0 < open * 11 / 10, "the book is {} pixels large at {:.3} s, and open before us {open}", most.0, most.1);
        }
    }
}
