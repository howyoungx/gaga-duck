//! It shuts the book, takes a bite of it for a bookmark, and sits down on it: over. What is in there sees that differently.
use super::ease::{back_out, face, nods, part, put, sized, smooth, spot, turned, within};
use super::{seat, Part, Read, LARGE, LEANS, MIDDLE, OPEN};
use crate::acts::keys::{k, osc, wings};
use crate::acts::Ctx;
use crate::canvas::Canvas;
use crate::fx::{shade, Bit};
use crate::mien;
use crate::pose::LIMP;
use crate::props::popup::{self, Book, Card, CLOSED};
use crate::props::toys::{BOOK, ON_IT};
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::util::{bump, hold, lerp};
use glam::{vec2, vec3, Affine3A, Mat3, Vec2, Vec3};
use std::f32::consts::PI;

/// How it ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// The fish comes back, larger, and is a hat.
    Hat,
    /// It lifts the cover a little: there they stand, all of them, and look at it.
    Rise,
    /// The book has it, too. It is one of the things that stand up in there.
    Page,
    /// Hardly ever: the owl on the cover has fallen asleep over it.
    Owl,
}
impl End {
    /// Something is in the air so many seconds after it has begun, or on its way (see `Read::flies`).
    pub fn flies(self, u: f32) -> bool {
        let all: &[[f32; 2]] = match self {
            End::Hat => &[[0.0, 1.25], [4.0, 9.0]],
            End::Rise => &[[0.1, 1.15], [2.7, 3.8]],
            End::Page => &[[0.0, 1.65], [3.4, 3.9]],
            End::Owl => &[[0.0, 0.6], [3.3, 9.0]],
        };
        all.iter().any(|a| (a[0]..a[1]).contains(&u))
    }
}

/// It bites; it lies on the ground, and the duck on it; what is in there knocks; it is over.
const SHUTS: f32 = 0.30;
const BITE: f32 = 0.80;
const DOWN: f32 = 1.72;
const LANDS: f32 = 2.12;
const KNOCKS: [f32; 3] = [2.62, 3.02, 3.36];
const BANG: f32 = 3.72;
/// Then the book, or the duck, is on its way (see `Read::flies`).
pub const SHUTTING: [[f32; 2]; 3] = [[0.0, 0.65], [DOWN - 0.05, LANDS + 0.15], [KNOCKS[0] - 0.05, 9.0]];
/// It gets up, and its tuft has caught on the ribbon; that is tight; it comes out of the book, and both of them are gone.
const TIGHT: f32 = 0.30;
const PLOP: f32 = 0.62;
pub const GONE: f32 = 0.92;
/// So far it goes with one step on the tips of its toes.
const STRIDE: f32 = 0.36;
/// It sits on the shut book, so high up; where the back of that is.
const HIGH: f32 = 0.20;
const BACK: f32 = -0.10;

/// What stands around at the end.
#[derive(Clone, Copy, Default)]
pub struct Show {
    hood: Option<Hood>,
    /// All that is in the book, in a row: how far they have come out of it, and how far their eyes are shut.
    row: Option<[f32; 2]>,
    /// Which drawings are among them.
    flat: [usize; 2],
    /// It is of paper itself, and here is its rim.
    rim: Option<Affine3A>,
}
#[derive(Clone, Copy)]
struct Hood {
    /// Where it flies; and how much of it sits on the head already, 0 to 1.
    at: Vec3,
    on: f32,
    /// Its mouth looks to us (0), down (a quarter turn), up (minus that).
    turn: f32,
    size: f32,
    /// How far it is still above its place.
    lift: f32,
    /// How far its eyes are shut.
    blinks: f32,
    roll: f32,
}
/// The middle of the head that it swallows; and how far back it sits on that: its upper lip is on the crown, and the lower one on the
/// breast, so that all of its mouth is seen.
const HEAD: Vec3 = vec3(0.0, 1.16, 0.12);
const WORN: f32 = -0.42;

impl Show {
    /// How much higher than its head all of it is.
    pub fn high(&self) -> f32 {
        self.hood.map_or(0.0, |h| 0.36 * h.on)
    }
    #[optimize(size)]
    pub fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam, k: f32) {
        if let Some([up, _]) = self.row {
            for i in 0..ROW.len() {
                let (at, out) = (stands(i, up), jumps(i, up));
                shade(c, body, cam.at(vec3(at.x, 0.0, at.z)), vec2(0.17, 0.05) * cam.unit * out, 0.24 * out * k);
            }
        }
    }
    /// `k`: so large all of it is; `off`: something else begins, and that has gone so far.
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, k: f32, off: f32, cam: &Cam) {
        if let Some(h) = self.hood {
            let cam = &if h.on > 0.5 { cam.worn() } else { *cam };
            let turn = turned(h.turn, 0.0, h.roll);
            // It is pressed flat with what is in it, but only half as much.
            let (hard, soft) = (rig.hook(Hook::Crown), rig.snug(Hook::Crown));
            // (Off with it first, up, and only there it gets smaller: else its tail and its fins would come through the head.)
            let lift = h.lift + 1.5 * off * h.on;
            let on = within(&Affine3A { matrix3: (hard.matrix3 + soft.matrix3) * 0.5, ..hard }, put(Vec3::splat(h.size), turn, HEAD - rig.hook_rest(Hook::Crown) + Vec3::Y * lift));
            let free = put(Vec3::splat(h.size), turn, h.at);
            let mut place = on;
            place.translation = free.translation.lerp(on.translation, h.on);
            if h.on >= 1.0 && lift < 0.01 {
                place = popup::hood_before(rig, place, &put(Vec3::ONE, turned(WORN, 0.0, 0.0), HEAD), cam);
            }
            popup::hood(rig, &sized(&place, k.min(1.0)), h.blinks, cam);
        }
        if let Some(at) = self.rim {
            popup::card(rig, Card::Rim, &sized(&at, k.min(1.0)), cam);
        }
        if let Some([up, blink]) = self.row {
            for (i, what) in ROW.iter().enumerate() {
                let out = jumps(i, up);
                if out <= 0.02 {
                    continue;
                }
                let (at, lean) = (stands(i, up), 0.10 * ((i % 3) as f32 - 1.0));
                let place = |size: f32, off: Vec3| put(Vec3::splat(size * out * k.min(1.0)), turned(0.0, 0.0, lean), at + off * out);
                let (size, eyes) = match what {
                    Out::Flat(n) => {
                        popup::card(rig, super::FLAT[self.flat[*n]].0, &place(0.95, Vec3::ZERO), cam);
                        (0.052, vec3(0.0, 0.045, 0.045))
                    }
                    Out::Corn => {
                        let food = crate::props::food::Food::new(0);
                        food.draw(rig, &place(0.85, Vec3::ZERO), food.after(3), cam);
                        (0.050, vec3(0.0, 0.02, 0.100))
                    }
                    Out::Card(card, size) => {
                        popup::card(rig, *card, &place(*size, Vec3::ZERO), cam);
                        // (There is less of a moon.)
                        if *card == Card::Moon { (0.044, vec3(-0.122, 0.035, 0.050)) } else { (0.055, vec3(0.0, 0.035, 0.050)) }
                    }
                    Out::Fish => {
                        popup::fish(rig, &within(&place(0.78, vec3(0.04, 0.13, 0.0)), Affine3A::from_rotation_z(1.45)), 0.35, 0.0, cam);
                        continue;
                    }
                };
                let look = vec2((-at.x * 0.9).clamp(-1.0, 1.0), 0.95);
                popup::eyes(rig, &within(&place(1.0, Vec3::ZERO), Affine3A::from_translation(eyes)), size, look, blink, cam);
            }
        }
    }
}

/// Those that come out, from the left to the right.
enum Out { Flat(usize), Corn, Card(Card, f32), Fish }
const ROW: [Out; 6] = [Out::Flat(0), Out::Corn, Out::Card(Card::Sun, 0.62), Out::Fish, Out::Card(Card::Moon, 0.95), Out::Flat(1)];
/// So much of this one has come out.
fn jumps(i: usize, up: f32) -> f32 {
    smooth(0.0, 0.5, up * 1.5 - 0.10 * [2.0, 0.0, 4.0, 1.0, 3.0, 5.0][i])
}
fn stands(i: usize, up: f32) -> Vec3 {
    let u = part(0.0, 0.5, up * 1.5 - 0.10 * [2.0, 0.0, 4.0, 1.0, 3.0, 5.0][i]);
    let to = vec3((i as f32 - 2.5) * 0.385, 0.185, 1.02 - 0.05 * (i as f32 - 2.5).abs());
    // (Out of the gap under the cover, all along that; and low: before the belly nobody knows where they come from.)
    vec3(0.45 * to.x, 0.09, 0.60).lerp(to, smooth(0.0, 1.0, u)) + Vec3::Y * 0.26 * bump(u)
}

/// So far along a way that leaves the first of these places towards the second, and comes to the last one from the third.
fn curve([a, b, c, d]: [Vec3; 4], t: f32) -> Vec3 {
    let v = 1.0 - t;
    a * (v * v * v) + b * (3.0 * v * v * t) + c * (3.0 * v * t * t) + d * (t * t * t)
}

/// How far the book reaches on the stage: its lowest corner, and its highest one.
#[optimize(size)]
fn ends_of(b: &Book) -> [Vec3; 2] {
    let (s, o) = b.open.sin_cos();
    let (mut low, mut high) = (Vec3::splat(9.0), Vec3::splat(-9.0));
    for x in [-1.0, 0.0, 1.0] {
        for y in [-1.0, 1.0] {
            let p = spot(&b.place, vec3(BOOK.x * o * x, BOOK.y * y, BOOK.x * s * x * x));
            (low, high) = (low.min(p), high.max(p));
        }
    }
    [low, high]
}
/// Somebody who presses here (on the stage) means the book: also a little beside it.
pub fn covers(b: &Book, at: Vec2) -> bool {
    let [low, high] = ends_of(b);
    (low.x - 0.10..high.x + 0.10).contains(&at.x) && (low.y - 0.20..high.y + 0.05).contains(&at.y)
}
/// The soft shade of the book on the ground: right under it, and paler the higher it is.
#[optimize(size)]
pub fn shadow(c: &mut Canvas, body: &Canvas, cam: &Cam, b: &Book, k: f32) {
    let [low, high] = ends_of(b);
    let (mid, half) = ((low + high) * 0.5, (high - low) * 0.5);
    let far = 1.0 / (1.0 + 2.5 * low.y.max(0.0));
    shade(c, body, cam.at(vec3(mid.x, 0.0, lerp(mid.z, high.z, 0.55))), vec2(1.16 * half.x + 0.05, 0.075 + 0.16 * half.z) * cam.unit * lerp(0.7, 1.0, far), 0.34 * far * k);
}

impl Read {
    /// The book on the ground, its back behind the duck; `open`: how far the cover on top is still down.
    #[optimize(size)]
    fn lying(&self, open: f32, times: u32) -> Book {
        let size = LARGE;
        let mut b = Book { place: Affine3A::IDENTITY, open, times, look: Vec2::ZERO, shut: [ON_IT, 1.0] };
        let turn = turned(-(CLOSED - open), 0.0, 0.0) * turned(0.0, 0.0, 0.5 * PI);
        b.place = put(Vec3::splat(size), turn, vec3(0.0, (0.027 + b.apart()) * size, BACK));
        b
    }

    /// It claps it shut, and looks at the cover. Then it tastes it; and then it knows a better use for a book.
    #[optimize(size)]
    pub(super) fn shuts(&mut self, c: &mut Ctx, was: f32) {
        let u = self.u;
        let at = |x: f32| u >= x && was < x;
        if at(BITE) {
            self.corner = true;
        }
        let times = self.times(c);
        let p = &mut *c.pose;
        let sits = smooth(DOWN + 0.02, DOWN + 0.16, u);
        seat(p, 1.0);
        // In front of its beak, the corner first. (Then lower: it wants to see who is looking.)
        let (claps, up) = (part(0.0, SHUTS, u), smooth(0.22, 0.60, u));
        let size = lerp(self.big, LARGE, up);
        let taste = MIDDLE.lerp(vec3(-0.33, 0.63 - 0.12 * smooth(BITE + 0.06, BITE + 0.26, u), 0.96), up) + vec3(0.0, 0.10 * bump(claps), 0.0);
        let nibble = hold(u - BITE + 0.14, 0.24, 0.10, 0.10);
        let turn = turned(-LEANS * (1.0 - claps), -0.5 * PI * smooth(0.0, 1.0, claps), PI * up + 0.10 * nibble + 0.05 * osc(u, 1.6) * hold(u - 0.95, 0.75, 0.1, 0.1));
        let open = lerp(OPEN, CLOSED, claps * claps);
        let place = Book::at(taste + vec3(0.02, 0.03, -0.02) * nibble, turn, size, open);
        let down = smooth(DOWN, LANDS - 0.10, u);
        let lies = self.lying(CLOSED, times);
        // What is in there knocks from below, harder each time.
        let knock: f32 = KNOCKS.iter().zip([0.45, 0.75, 1.15]).map(|(a, k)| k * bump(part(*a, a + 0.24, u))).sum();
        let book = if down > 0.0 {
            let mut b = self.lying(CLOSED - 0.10 * knock, times);
            let (_, q, m) = place.to_scale_rotation_translation();
            let (_, r, n) = b.place.to_scale_rotation_translation();
            b.place = put(Vec3::splat(LARGE), q.slerp(r, down), m.lerp(n, down) + vec3(0.0, 0.0, 0.38) * bump(down));
            b.place.translation.y = b.place.translation.y.max(lies.place.translation.y);
            // (The owl on it shuts its eyes before somebody sits down on them.)
            let shut = smooth(0.0, 0.35, down);
            b.shut = [if down < 1.0 { shut } else { ON_IT }, shut];
            b
        } else {
            Book { place, open, times, look: Vec2::ZERO, shut: [0.0; 2] }
        };
        self.show = super::Show { book: Some(book), ..self.show };

        face(p, &mien::SMILE, -0.15, -0.8, 1.0);
        nods(p, -0.08, 0.0, 0.0, smooth(0.0, 0.2, u));
        if self.snaps {
            // They have shut it, right before its beak.
            let jumps = hold(u, 0.55, 0.04, 0.16);
            mien::STARTLED.on(p, jumps);
            p.lean.x += 0.18 * jumps;
            p.head.x += 0.20 * jumps;
        }
        // It holds it in front of it with both wings.
        let holds = smooth(0.15, 0.40, u) * smooth(DOWN + 0.10, DOWN, u);
        wings(p, -0.10 * holds, 1.30 * holds);
        face(p, &mien::CRAVING, -0.05, -0.55, hold(u - 0.42, 0.40, 0.08, 0.05));
        p.beak = p.beak.max(0.95 * k!(u; 0.56 0, 0.68 1, 0.76 1, 0.81 0));
        nods(p, -0.12, 0.10, 0.05, nibble);
        p.crane += vec3(0.0, -0.02, 0.06) * nibble;
        let eats = smooth(BITE + 0.04, BITE + 0.12, u) * smooth(DOWN + 0.05, DOWN - 0.10, u);
        face(p, &mien::chewing(u), 0.0, 0.12, eats);

        // Up, and down on it.
        let hop = bump(part(DOWN + 0.06, LANDS, u));
        p.at.y += HIGH * smooth(DOWN + 0.10, LANDS - 0.08, u) + 0.40 * hop + 0.075 * knock;
        p.squash += -0.07 * hold(u - DOWN + 0.10, 0.22, 0.08, 0.10) + 0.06 * hop - 0.12 * k!(u; 2.08 0, 2.18 1, 2.32 -0.4, 2.48 0.15, 2.60 0);
        wings(p, p.wing[0].raise + 1.1 * hop, p.wing[0].swing);
        let content = smooth(LANDS, LANDS + 0.15, u);
        face(p, &mien::SMUG, 0.0, 0.1, content);
        // Knock, knock. What was that? It looks down; at you; and makes itself heavy.
        let hears = smooth(KNOCKS[0] + 0.05, KNOCKS[0] + 0.15, u);
        face(p, &mien::SURPRISED, 0.0, -0.95, hears);
        let you = smooth(KNOCKS[1] + 0.05, KNOCKS[1] + 0.14, u);
        face(p, &mien::STARTLED, 0.0, 0.05, you);
        p.beak *= 1.0 - 0.7 * hears;
        p.head.x -= 0.20 * hears * (1.0 - you);
        p.squash += 0.05 * knock;
        p.tuft.x += 0.10 * osc(u, 9.0) * hears;
        wings(p, p.wing[0].raise + 0.35 * knock + 0.25 * you, p.wing[0].swing);
        self.grip = smooth(0.12, 0.0, u) * (1.0 - sits);

        c.score(was, u, &[(SHUTS, Thud, 1.7, 0.8), (BITE, Crunch, 0.95, 0.95), (BITE + 0.32, Chew, 1.05, 0.55), (DOWN + 0.10, Flap, 1.2, 0.35), (LANDS, Thud, 0.95, 0.9), (LANDS + 0.02, DuangBelly, 0.95, 0.6), (KNOCKS[0], Bonk, 0.70, 0.6), (KNOCKS[1], Bonk, 0.78, 0.8), (KNOCKS[2], Bonk, 0.86, 1.0)]);
        if at(SHUTS) {
            c.fx.pop(Bit::Puff, vec2(0.30, 0.62), c.rng);
            c.fx.pop(Bit::Puff, vec2(-0.34, 0.62), c.rng);
        }
        if at(BITE) {
            for x in [-0.08, 0.04, 0.14] {
                c.fx.pop(Bit::Crumb(0xFFE9BE), vec2(x, 0.95), c.rng);
            }
            c.soft.kick(Node::Head, vec3(0.0, -1.0, 0.6));
            // They have read it: that is so whatever comes now.
            self.both.earn(c, 8.0 + (1.2 * self.turned as f32).min(6.0));
            self.both.done(c, (self.turned).clamp(1, 40));
        }
        if at(BITE + 0.42) && !self.alone {
            self.both.say(c, "done");
        }
        if at(LANDS) {
            c.soft.bounce(-1.6);
            c.soft.kick(Node::Belly, vec3(0.0, -1.0, 0.0));
            for x in [-0.55, 0.55] {
                c.fx.pop(Bit::Puff, vec2(x, 0.04), c.rng);
            }
        }
        for a in KNOCKS {
            if at(a) {
                c.soft.kick(Node::Butt, vec3(0.0, 1.6, 0.0));
                c.soft.kick(Node::Tuft, vec3(0.4, 1.0, 0.0));
            }
        }
        if at(KNOCKS[0]) {
            self.end = match self.both.ending(c) {
                "rise" => End::Rise,
                "page" => End::Page,
                "owl" => End::Owl,
                _ => End::Hat,
            };
        }
        if u >= BANG {
            self.goes(Part::Ends);
            if self.end == End::Owl && c.free(self.side) > 1.5 {
                // It goes off to the other side: there the cross would be on its tuft.
                self.cross = self.side;
            }
        }
    }

    #[optimize(size)]
    pub(super) fn ends(&mut self, c: &mut Ctx, was: f32) {
        let mut flat = self.pages.iter().filter_map(|l| if let super::Leaf::Flat(k) = l { Some(*k) } else { None });
        self.show.ends.flat = [flat.next().unwrap_or(0), flat.next().unwrap_or(1)];
        let over = match self.end {
            End::Hat => self.hat(c, was),
            End::Rise => self.rise(c, was),
            End::Page => self.paper_duck(c, was),
            End::Owl => self.owl(c, was),
        };
        if over {
            self.goes(Part::Leaves);
        }
    }

    /// Bang. The cover flies up, and it with that. What comes down again is the fish, and the duck is in it.
    #[optimize(size)]
    fn hat(&mut self, c: &mut Ctx, was: f32) -> bool {
        const LANDS: f32 = 0.60;
        const FACE: f32 = 1.02;
        const SAYS: f32 = 2.42;
        const OFF: f32 = 4.05;
        let u = self.u;
        let at = |x: f32| u >= x && was < x;
        // On a narrow screen it goes up more steeply: it is as wide as three ducks.
        let wide = self.side * ((c.free(self.side) - 1.70) / 0.55).clamp(0.10, 1.0);
        let times = self.times(c);
        let p = &mut *c.pose;
        let fly = part(0.0, LANDS, u);
        let back = smooth(OFF + 0.52, OFF + 0.68, u);
        let open = lerp(CLOSED, OPEN, back_out(part(0.0, 0.16, u))).max(0.0);
        self.show.book = Some(self.lying(lerp(open, CLOSED, back), times));
        seat(p, 1.0 - 0.6 * bump(fly));
        p.at.y += lerp(HIGH, 0.075, smooth(0.5, 1.0, fly)) + 0.55 * bump(fly);
        let lands = u - LANDS;
        p.squash += 0.13 * bump(part(0.0, 0.8, fly)) - 0.20 * k!(lands; -0.02 0, 0.08 1, 0.24 -0.35, 0.40 0.15, 0.55 0);
        wings(p, 1.9 * bump(fly) + 0.15 * smooth(0.0, 0.1, lands), 0.0);
        mien::STARTLED.on(p, 1.0);
        // The fish: out of the book with its mouth up, over in the air, and down over the head like the lid of a pot.
        let rises = part(0.03, LANDS, u);
        let way = [vec3(0.10, 0.45, 0.80), vec3(1.30 * wide, 1.45, 1.35), vec3(0.75 * wide, 3.05, 1.05), HEAD + vec3(0.0, 0.75, 0.0)];
        let off = smooth(OFF + 0.12, OFF + 0.54, u);
        let plop = back_out(part(FACE, FACE + 0.20, u));
        let mut h = Hood {
            at: curve(way, rises),
            on: smooth(0.86, 1.0, rises),
            turn: lerp(0.5 * PI, WORN, plop),
            size: lerp(0.22, 1.0, smooth(0.0, 0.85, rises)),
            lift: 0.16 * (1.0 - plop) - 0.10 * bump(part(0.0, 0.16, lands)),
            blinks: hold(u - 1.99, 0.26, 0.06, 0.08),
            roll: 0.05 * osc(lands, 3.0) * smooth(0.5, 0.0, lands) * smooth(0.0, 0.02, lands),
        };
        if rises < 1.0 {
            // Mouth up, once over, mouth down.
            h.turn = -0.5 * PI - PI * smooth(0.25, 0.85, rises);
        }
        // Its tail twitches: that is all that can be seen of anybody's feelings.
        h.roll += 0.07 * osc(lands - 0.16, 6.0) * hold(lands - 0.16, 0.20, 0.03, 0.08);
        // Nothing moves. It blinks; and so does the hat.
        let still = smooth(FACE + 0.05, FACE + 0.20, u);
        face(p, &mien::SPEECHLESS.strong(0.8), 0.0, 0.0, still);
        let blink = hold(u - 1.70, 0.17, 0.05, 0.07);
        for e in &mut p.face.eye {
            e.lower = lerp(e.lower, -0.6, blink);
        }
        p.life = 0.0;
        // Under that its curl has to lie down.
        p.tuft += LIMP * (1.3 * smooth(0.90, 1.0, rises) * (1.0 - off));
        // Quite becoming, is it not?
        let wears = smooth(SAYS - 0.05, SAYS + 0.12, u) * smooth(OFF + 0.05, OFF - 0.05, u);
        face(p, &mien::SMUG, 0.0, 0.10, smooth(SAYS - 0.05, SAYS + 0.12, u));
        let turns = k!(u; 2.42 0, 2.75 1, 3.15 1, 3.55 -1, 3.90 -1, 4.05 0);
        p.yaw += 0.30 * turns * self.side;
        nods(p, 0.10, 0.10 * turns * self.side, 0.08 * turns * self.side, wears);
        p.squash += 0.03 * wears;
        self.talks = if at(SAYS) { 0.0 } else { self.talks };
        if self.talks < 1.2 && u > SAYS {
            p.beak = p.beak.max(0.08 + 0.26 * osc(self.talks, 3.6).abs() * smooth(1.2, 1.0, self.talks));
        }
        // Off with it, and back where it belongs.
        let grabs = hold(u - OFF, 0.55, 0.10, 0.12);
        wings(p, p.wing[0].raise + 1.45 * grabs, 0.35 * grabs);
        p.squash += -0.07 * hold(u - OFF, 0.16, 0.08, 0.06) + 0.08 * hold(u - OFF - 0.12, 0.22, 0.06, 0.12);
        if off > 0.0 {
            // (Up over its head, and small by then; and only from there down before its face: it is no ghost.)
            h.on = smooth(0.12, 0.0, off);
            h.at = curve([HEAD, vec3(0.0, 4.0, 0.0), vec3(0.0, 1.9, 3.0), vec3(0.0, 0.10, 0.70)], off);
            h.turn = lerp(WORN, 0.45 * PI, smooth(0.3, 1.0, off));
            h.size = lerp(1.0, 0.45, smooth(0.0, 0.40, off)) * lerp(1.0, 0.28, smooth(0.6, 1.0, off));
            h.lift = 0.4 * off;
        }
        if u > 0.03 && off < 1.0 {
            self.show.ends.hood = Some(h);
        }
        c.score(was, u, &[(0.0, DuangHead, 0.75, 0.9), (0.02, Surprise, 1.05, 0.7), (0.05, Whoosh, 1.1, 0.7), (LANDS, SquishIn, 0.75, 1.0), (LANDS + 0.01, Thud, 0.85, 0.9), (LANDS + 0.18, Muffled, 0.9, 0.6), (FACE, Pop, 0.72, 1.0), (OFF + 0.14, Pop, 0.95, 0.8), (OFF + 0.50, Gulp, 0.8, 0.6), (OFF + 0.66, Thud, 1.5, 0.7)]);
        if at(0.0) || was <= 0.0 {
            c.soft.bounce(1.8);
            for x in [-0.6, -0.3, 0.3, 0.6] {
                c.fx.pop(Bit::Puff, vec2(x, 0.15), c.rng);
            }
        }
        if at(LANDS) {
            c.soft.bounce(-2.0);
            c.soft.kick(Node::Belly, vec3(0.0, -1.2, 0.0));
            for x in [-0.7, 0.7] {
                c.fx.pop(Bit::Puff, vec2(x, 0.05), c.rng);
                c.fx.pop(Bit::Drop, vec2(0.8 * x, 0.9), c.rng);
            }
        }
        if at(FACE) {
            c.soft.kick(Node::Head, vec3(0.0, 0.0, 1.6));
        }
        if at(SAYS) {
            self.both.say(c, "hat");
        }
        u > OFF + 0.78
    }

    /// It wants to see what that was, and lifts the cover, but only a little.
    #[optimize(size)]
    fn rise(&mut self, c: &mut Ctx, was: f32) -> bool {
        const OUT: f32 = 0.55;
        const BACK: f32 = 2.75;
        const SITS: f32 = 3.62;
        let u = self.u;
        let at = |x: f32| u >= x && was < x;
        let times = self.times(c);
        let p = &mut *c.pose;
        seat(p, 1.0);
        // Up again: it is slower than they are.
        let lifts = smooth(0.18, 0.45, u) * smooth(SITS, BACK + 0.35, u);
        self.show.book = Some(self.lying(CLOSED - 0.34 * lifts, times));
        p.at.y += HIGH + 0.10 * lifts;
        p.lean.x -= 0.16 * lifts;
        p.head.x -= 0.20 * lifts;
        p.hips.z -= 0.05 * lifts;
        wings(p, 0.12 * lifts, 0.95 * lifts);
        face(p, &mien::CURIOUS, 0.0, -0.95, 1.0);
        let up = part(OUT, OUT + 0.55, u) * (1.0 - part(BACK, BACK + 0.70, u));
        // There they stand. They look at it, it looks at them. One blinks, and then all the others.
        let still = smooth(OUT + 0.30, OUT + 0.42, u);
        face(p, &mien::STARTLED.strong(0.8), 0.0, -0.85, still);
        p.beak = lerp(p.beak, 0.10, still);
        p.life *= 1.0 - still;
        let blink = hold(u - 1.72, 0.17, 0.05, 0.07);
        for e in &mut p.face.eye {
            e.lower = lerp(e.lower, -0.6, blink);
        }
        let you = hold(u - 2.32, 0.40, 0.07, 0.08);
        p.face.look = [0.0, lerp(p.face.look[1], 0.08, you)];
        p.head.x += 0.16 * you;
        self.show.ends.row = (up > 0.0).then_some([up, hold(u - 2.02, 0.20, 0.06, 0.08)]);
        // Nothing. There was nothing. It sits down on that, harder.
        let sits = smooth(SITS - 0.06, SITS + 0.06, u);
        face(p, &mien::SMUG, 0.75 * self.side, 0.55, sits);
        nods(p, 0.18, 0.28 * self.side, 0.0, sits);
        p.squash += -0.15 * k!(u; 3.56 0, 3.68 1, 3.84 0.35, 4.10 0.50, 4.60 0.35) + 0.05 * hold(u - SITS + 0.18, 0.16, 0.06, 0.05);
        // One last knock from below.
        let knock = bump(part(4.22, 4.44, u));
        p.at.y += 0.05 * knock;
        p.face.look = [lerp(p.face.look[0], 0.0, hold(u - 4.24, 0.4, 0.06, 0.1)), lerp(p.face.look[1], -0.8, hold(u - 4.24, 0.4, 0.06, 0.1))];
        for i in 0..6 {
            if at(OUT + 0.08 + 0.07 * i as f32) {
                c.sound(Pop, 1.0 + 0.09 * i as f32, 0.6);
            }
            if at(BACK + 0.08 + 0.09 * i as f32) {
                c.sound(Tick, 1.5 - 0.09 * i as f32, 0.45);
            }
        }
        c.score(was, u, &[(0.22, Rustle, 0.8, 0.5), (SITS, Thud, 0.8, 1.0), (SITS + 0.02, DuangBelly, 0.8, 0.8), (4.22, Bonk, 0.7, 0.45), (4.05, Hum, 1.3, 0.4)]);
        if at(SITS) {
            c.soft.bounce(-2.0);
            c.soft.kick(Node::Belly, vec3(0.0, -1.4, 0.0));
        }
        u > 4.95
    }

    /// Snap. For a while there is only a book. Then it opens by itself, and there is one thing more in it that stands up.
    #[optimize(size)]
    fn paper_duck(&mut self, c: &mut Ctx, was: f32) -> bool {
        const SNAP: f32 = 0.30;
        const OPENS: f32 = 1.35;
        const POPS: f32 = 3.45;
        let u = self.u;
        let at = |x: f32| u >= x && was < x;
        let times = self.times(c);
        let p = &mut *c.pose;
        let gone = smooth(0.10, SNAP, u) * (1.0 - smooth(OPENS + 0.02, OPENS + 0.20, u));
        let jaws = 0.95 * hold(u, SNAP, 0.14, 0.10);
        let burp = 0.16 * bump(part(0.80, 1.04, u));
        let opens = back_out(part(OPENS, OPENS + 0.22, u));
        let shuts = smooth(POPS + 0.02, POPS + 0.14, u);
        let open = lerp(CLOSED - jaws - burp, OPEN, opens).max(0.0);
        self.show.book = Some(self.lying(lerp(open, CLOSED, shuts), times));
        let is_card = u >= OPENS && u < POPS;
        let grows = back_out(part(POPS, POPS + 0.20, u));
        if u < OPENS {
            seat(p, 1.0);
            mien::STARTLED.on(p, 1.0);
            wings(p, 1.9 * smooth(0.05, 0.14, u), 0.0);
            p.at.y += lerp(HIGH + 0.10 * bump(part(0.0, 0.12, u)), 0.12, gone);
            p.size = lerp(1.0, 0.02, gone);
        } else {
            // Stiff, straight, as if it had been cut out.
            p.size = lerp(0.46 * opens.max(0.05), 1.0, grows);
            p.at.y += lerp(0.07, HIGH, shuts) + 0.30 * bump(part(POPS, POPS + 0.30, u));
            p.pitch -= 1.45 * (1.0 - opens);
            wings(p, lerp(0.95, 0.4 * (1.0 - smooth(0.2, 0.5, u - POPS)), grows.min(1.0)), 0.0);
            p.life = 0.0;
            face(p, &mien::SPEECHLESS.strong(0.55), 0.0, 0.0, 1.0);
            let t = u - OPENS - 0.16;
            p.roll += 0.17 * osc(t, 1.9) * hold(t, 1.62, 0.02, 0.40) * f32::from(is_card);
            let winks = hold(u - 2.72, 0.34, 0.06, 0.08);
            mien::WINK.flip().on(p, winks);
            mien::HAPPY.on(p, grows.min(1.0));
            seat(p, smooth(POPS + 0.12, POPS + 0.30, u));
            p.squash += 0.12 * k!(u; 3.45 0, 3.55 1, 3.75 -0.9, 3.95 0.3, 4.10 0);
            // Cut out with a rim, as everything else in there. It bursts out of that; the paper folds up behind it.
            if is_card {
                let [o, x, y, z] = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z].map(|v| Rig::place(p, v));
                self.stood = Affine3A::from_mat3_translation(Mat3::from_cols(x - o, y - o, z - o), o);
            }
            let folds = part(POPS, POPS + 0.14, u);
            self.show.ends.rim = (folds < 1.0).then(|| within(&self.stood, Affine3A::from_scale(vec3(1.0, 1.0 - 0.98 * folds, 1.0))));
        }
        c.score(was, u, &[(SNAP, Thud, 1.0, 1.0), (SNAP + 0.01, Bonk, 0.6, 0.6), (0.82, Gulp, 0.7, 0.8), (OPENS, Rustle, 1.0, 0.8), (OPENS + 0.10, Pop, 1.6, 0.8), (OPENS + 0.35, Tick, 1.9, 0.35), (OPENS + 0.61, Tick, 1.7, 0.30), (OPENS + 0.87, Tick, 1.9, 0.25), (POPS, Pop, 0.8, 1.0), (POPS + 0.02, DuangBelly, 1.1, 0.7), (POPS + 0.30, Proud, 1.1, 0.6)]);
        if at(SNAP) {
            for x in [-0.45, 0.0, 0.45] {
                c.fx.pop(Bit::Puff, vec2(x, 0.12), c.rng);
            }
        }
        if at(0.84) {
            c.fx.pop(Bit::Feather, vec2(0.10, 0.22), c.rng);
        }
        if at(POPS) {
            c.soft.bounce(2.0);
            for x in [-0.5, 0.5] {
                c.fx.pop(Bit::Star, vec2(x, 0.6), c.rng);
            }
        }
        u > POPS + 0.95
    }

    /// It turns the cover round to look at it once more. The owl on it can hardly keep its eyes open; and off it is. So it leaves, on the
    /// tips of its toes.
    #[optimize(size)]
    fn owl(&mut self, c: &mut Ctx, was: f32) -> bool {
        const STANDS: f32 = 0.55;
        const SLEEPS: f32 = 2.35;
        const TIPTOE: f32 = 3.35;
        let u = self.u;
        let at = |x: f32| u >= x && was < x;
        let times = self.times(c);
        let p = &mut *c.pose;
        // Off the book, and that stands up beside its feet, the owl to us.
        let up = smooth(0.08, STANDS, u);
        let (s, steps) = (-self.side, part(TIPTOE, TIPTOE + 1.65, u));
        let lies = self.lying(CLOSED, times);
        let (_, q, _) = lies.place.to_scale_rotation_translation();
        let open = lerp(CLOSED, 0.34, smooth(0.25, STANDS + 0.10, u));
        let turn = q.slerp(turned(-0.16, PI, 0.0), up);
        let mid = spot(&lies.place, Vec3::Z * (0.5 * BOOK.x * CLOSED.sin())).lerp(vec3(0.18 * self.side, 0.40, 1.00), up);
        let dozes = k!(u; 1.35 0, 1.70 0.62, 1.85 0.62, 1.98 0.10, 2.35 1);
        let look = [k!(u; 0.7 0, 0.85 -1, 1.1 -1, 1.25 0) * 0.9, 0.0];
        // (Lying there it had them shut, and one of them on the ground: see `lying`. It opens them when it is on its feet.)
        let wakes = smooth(0.35, 0.75, up);
        let shut = [dozes, (dozes * 1.15).min(1.0)].map(|k| lerp(1.0, k, wakes));
        let mut b = Book { place: Book::at(mid, turn, LARGE, open), open, times, look: Vec2::from(look), shut: [if up < 0.25 { ON_IT } else { shut[0] }, shut[1]] };
        // (No corner of it goes through the ground while it gets up.)
        let (ground, [low, _]) = (lies.place.translation.y * (1.0 - up), ends_of(&b));
        b.place.translation.y += (ground - low.y).max(0.0) * smooth(1.0, 0.8, up);
        self.show.book = Some(b);
        seat(p, 1.0 - smooth(0.05, 0.35, u));
        p.at.y += HIGH * (1.0 - up) + 0.16 * bump(part(0.05, 0.40, u));
        face(p, &mien::CURIOUS, 0.2 * self.side, -0.9, 1.0);
        nods(p, -0.12, 0.10 * self.side, 0.16 * self.side, up * (1.0 - steps));
        // It yawns along; whoever sees that has to.
        let y = part(1.45, 2.35, u);
        if y > 0.0 && y < 1.0 {
            mien::yawn(y).on(p, 1.0);
        }
        // Hush.
        let hush = hold(u - SLEEPS - 0.20, 0.85, 0.12, 0.15);
        face(p, &mien::SMILE, 0.0, 0.10, smooth(SLEEPS + 0.10, SLEEPS + 0.25, u));
        p.wing[0].raise += 0.25 * hush;
        p.wing[0].swing += 1.75 * hush;
        p.face.purse = 0.9 * hush;
        p.head.z += 0.10 * hush;
        // Three steps, each foot high and slowly down; as long as there is room for them.
        let long = ((c.free(s) - 1.02) / 3.0).clamp(0.0, STRIDE);
        let p = &mut *c.pose;
        if steps > 0.0 {
            self.gone = s * 3.0 * long;
            let n = steps * 3.0;
            let (i, v) = (n.floor(), n.fract());
            let foot = i as usize % 2;
            p.at.x += s * long * (i + smooth(0.25, 0.85, v)).min(3.0);
            p.at.y += 0.035 * bump(v);
            p.yaw += 0.75 * s * smooth(0.0, 0.10, steps) * smooth(1.0, 0.94, steps);
            if n < 3.0 {
                p.foot[foot].at += vec3(0.0, 0.20 * bump(v), 0.06 * bump(v));
                p.foot[foot].pitch -= 0.35 * bump(v);
            }
            p.squash += 0.05 * bump(v);
            let out = smooth(0.0, 0.08, steps);
            for w in &mut p.wing {
                (w.raise, w.swing) = (lerp(w.raise, 0.55, out), lerp(w.swing, -0.15, out));
            }
            p.wing[0].raise += 0.10 * osc(n, 0.5);
            face(p, &mien::KEEN, -0.7 * s, -0.4, hold(u - TIPTOE - 0.55, 0.7, 0.1, 0.1));
        }
        c.score(was, u, &[(0.10, Flap, 1.2, 0.3), (STANDS, Thud, 1.5, 0.4), (1.50, Yawn, 1.35, 0.6), (2.45, Hum, 0.6, 0.5), (2.62, Whisper, 1.2, 0.5), (3.2, Snore, 1.5, 0.35), (TIPTOE + 0.45, Step, 1.6, 0.25), (TIPTOE + 1.00, Step, 1.7, 0.25), (TIPTOE + 1.55, Step, 1.6, 0.25)]);
        // Its tuft has caught on the ribbon as it turned away: with the last step that is out of the book.
        let out = part(TIPTOE + 1.50, TIPTOE + 1.80, u);
        self.show.band = Some([smooth(TIPTOE + 0.05, TIPTOE + 0.40, u), out]);
        if at(TIPTOE + 1.50) {
            self.plops(c);
        }
        // (They have gone before it is measured from where it stands then.)
        for a in [2.55, 3.10] {
            if at(a) {
                c.fx.pop(Bit::Zed, vec2(0.55 * self.side, 0.90), c.rng);
            }
        }
        u > TIPTOE + 1.95
    }

    /// The ribbon is out of the book, and from now on it wears that.
    fn plops(&mut self, c: &mut Ctx) {
        self.both.mark(c);
        c.sound(Pop, 1.25, 0.9);
        c.soft.kick(Node::Tuft, vec3(0.0, -1.0, -1.6));
        c.soft.kick(Node::Head, vec3(0.0, 0.5, -0.7));
    }

    /// Up from its behind. But the ribbon that marks the page has caught on its tuft: up to where that is tight, and then it is out. The
    /// book goes back to wherever it has come from.
    #[optimize(size)]
    pub(super) fn leaves_us(&mut self, c: &mut Ctx, was: f32) {
        let (u, times) = (self.u, self.both.past(c).times + 1);
        let owl = self.end == End::Owl;
        let p = &mut *c.pose;
        let k = 1.0 - if owl { smooth(0.0, 0.30, u) } else { smooth(PLOP + 0.02, GONE - 0.02, u) };
        let mut b = match self.end {
            End::Owl => Book { place: Book::at(vec3(0.18 * self.side, 0.40, 1.00), turned(-0.16, PI, 0.0), LARGE, 0.34), open: 0.34, times, look: Vec2::ZERO, shut: [1.0; 2] },
            _ => self.lying(CLOSED, times),
        };
        b.place = sized(&b.place, k.max(0.001));
        if k > 0.01 {
            self.show.book = Some(b);
        }
        if owl {
            self.show.band = Some([1.0; 2]);
            mien::SMILE.on(p, 1.0);
            // There it stands from now on. (As long as the book is seen, all of it is measured from where it was; and as everything looks a
            // little different from elsewhere, it goes over to the new place by and by.)
            let [now, before] = [u, was].map(|u| smooth(0.30, 0.62, u));
            p.at.x += self.gone * (1.0 - now);
            c.walk.x += self.gone * (now - before);
            return;
        }
        // It bends down to it, to that side; up it comes with the ribbon, which does not want to; and then that does.
        let bows = hold(u, TIGHT, 0.16, 0.14);
        let up = smooth(TIGHT - 0.06, PLOP, u);
        let pulls = smooth(TIGHT, PLOP - 0.04, u) * smooth(PLOP + 0.10, PLOP, u);
        self.show.band = Some([smooth(0.12, TIGHT, u), part(PLOP, PLOP + 0.26, u)]);
        seat(p, 1.0 - up);
        p.at.y += HIGH * (1.0 - up) + 0.12 * bump(part(TIGHT, PLOP + 0.10, u));
        p.lean.z += 0.26 * bows + 0.05 * pulls;
        nods(p, -0.16, -0.22, 0.30, bows);
        nods(p, -0.05, 0.0, 0.16, pulls);
        p.tuft.x -= 0.5 * pulls;
        p.squash += 0.10 * pulls - 0.06 * hold(u - PLOP, 0.16, 0.04, 0.10);
        mien::SMILE.on(p, 1.0);
        face(p, &mien::KEEN, -0.6, -0.8, bows);
        face(p, &mien::SQUINT, -0.2, 0.6, pulls);
        face(p, &mien::SURPRISED, 0.0, 0.7, smooth(PLOP, PLOP + 0.06, u));
        c.score(was, u, &[(TIGHT - 0.08, Tick, 1.3, 0.5), (TIGHT + 0.04, Stretch, 1.3, 0.5)]);
        if u >= PLOP && was < PLOP {
            self.plops(c);
        }
    }
}
