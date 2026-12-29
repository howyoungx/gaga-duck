//! How it would rather not read. The book is there already: whoever presses that does not want to wait (balk.rs).
use super::ease::{back_out, face, nods, part, put, sized, smooth, turned, within};
use super::{seat, LARGE};
use crate::acts::keys::{k, osc, wings};
use crate::acts::together::says;
use crate::acts::{Act, Ctx, Flow, Reach};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien;
use crate::pose::{Pose, LIMP};
use crate::props::popup::{self, Book, Card, CLOSED};
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::util::{bump, hold, lerp};
use glam::{vec3, Vec2, Vec3};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// A book is a roof. It sits under it, and it rains.
    Roof,
    /// It has gone out. There is only a book here, with an owl on it, and two feet.
    Out,
    /// It has seen the cover: that will do. But something in there smells of corn.
    Cover,
}

pub struct Balk {
    how: How,
    side: f32,
    t: f32,
    times: u32,
    packs: f32,
}

impl Balk {
    pub fn new(how: How) -> Self {
        Balk { how, side: 0.0, t: 0.0, times: 0, packs: 0.0 }
    }
    #[optimize(size)]
    fn secs(&self) -> f32 {
        match self.how {
            How::Roof => 2.75,
            How::Out => 2.45,
            How::Cover => 2.65,
        }
    }
    /// Out of nowhere it is there, and back there it goes.
    fn there(&self) -> f32 {
        back_out(part(0.04, 0.24, self.t)) * smooth(self.secs(), self.secs() - 0.20, self.t)
    }

    /// The covers lie on its head like a gable. A page comes loose: now it rains in.
    #[optimize(size)]
    fn roof(&self, c: &mut Ctx, was: f32) {
        let (t, s, p) = (self.t, self.side, &mut *c.pose);
        seat(p, smooth(0.06, 0.26, t) * smooth(2.62, 2.40, t));
        p.squash -= 0.07 * k!(t; 0.20 0, 0.27 1, 0.40 -0.4, 0.55 0);
        face(p, &mien::SMUG, 0.0, 0.05, smooth(0.10, 0.24, t));
        p.head.x += 0.05 * smooth(0.30, 0.50, t);
        p.head.z += 0.05 * osc(t, 0.9);
        // Its wings are in its lap, and its curl lies under the roof.
        wings(p, -0.12, 0.85);
        p.tuft += LIMP * (1.2 * smooth(0.16, 0.24, t) * smooth(2.36, 2.22, t));
        let falls = smooth(1.50, 1.62, t);
        face(p, &mien::CURIOUS, 0.35 * s, 0.30, falls);
        p.squash -= 0.03 * bump(part(1.52, 1.75, t));
        // Well then: down with it.
        let off = smooth(1.95, 2.10, t);
        face(p, &mien::RESIGNED, 0.0, 0.0, off);
        wings(p, lerp(-0.12, 1.7, hold(t - 1.92, 0.62, 0.12, 0.2)), lerp(0.85, 0.25, off));
        p.squash += 0.04 * bump(part(2.2, 2.6, t));
        c.score(was, t, &[(0.22, Board, 1.2, 0.6), (1.52, Rustle, 1.6, 0.6), (2.0, Puff, 1.3, 0.3)]);
        if t >= 0.24 && was < 0.24 {
            c.soft.kick(Node::Head, vec3(0.0, -1.2, 0.0));
        }
        if t >= 0.42 && was < 0.42 {
            says_so(c, "roof");
        }
    }
    /// The owl is where its face was. One eye looks round the corner: are they still there? Then it is not here.
    #[optimize(size)]
    fn out(&self, c: &mut Ctx, was: f32) {
        let (t, s, p) = (self.t, self.side, &mut *c.pose);
        p.squash += 0.04 * k!(t; 0 0, 0.08 -1, 0.22 0.8, 0.40 0);
        mien::SMILE.on(p, 1.0);
        let peeps = back_out(part(1.32, 1.50, t)) * smooth(1.98, 1.90, t);
        face(p, &mien::KEEN, 0.15 * s, 0.10, smooth(1.2, 1.3, t));
        // (Wide awake, that one.)
        let you = smooth(1.66, 1.72, t);
        face(p, &mien::SURPRISED, 0.10 * s, 0.05, you);
        p.lean.z -= 0.20 * s * peeps;
        p.head.z -= 0.24 * s * peeps;
        p.crane.x += 0.20 * s * peeps;
        p.hips.x += 0.14 * s * peeps;
        p.tuft.x += 0.10 * osc(t, 1.4);
        for (i, f) in p.foot.iter_mut().enumerate() {
            // Its toes know that it is there.
            f.pitch += 0.30 * osc(t + 0.2 * i as f32, 2.4).max(0.0) * hold(t - 0.55, 0.65, 0.1, 0.1);
        }
        c.score(was, t, &[(0.10, Rustle, 1.2, 0.6), (1.36, Tick, 1.5, 0.35), (1.94, Rustle, 1.6, 0.5)]);
        if t >= 0.40 && was < 0.40 {
            says_so(c, "out");
        }
    }
    /// The cover. Yes. Good. It goes; the book opens a little, and the tip of a corn cob looks out. Backwards it comes back.
    #[optimize(size)]
    fn cover(&self, c: &mut Ctx, was: f32) {
        let (t, s, p) = (self.t, -self.side, &mut *c.pose);
        let looks = smooth(0.05, 0.20, t);
        face(p, &mien::KEEN, -0.35 * s, -0.8, looks);
        nods(p, -0.12, -0.20 * s, 0.0, looks);
        for a in [0.42, 0.66] {
            p.head.x -= 0.16 * bump(part(a, a + 0.20, t));
        }
        let knows = smooth(0.80, 0.90, t);
        face(p, &mien::SMUG, 0.6 * s, 0.2, knows);
        // Two steps there, and two back.
        let there = part(0.92, 1.48, t) * 2.0;
        let back = part(1.86, 2.42, t) * 2.0;
        let go = there.floor() + smooth(0.0, 1.0, there.fract());
        let come = back.floor() + smooth(0.0, 1.0, back.fract());
        p.at.x += s * 0.34 * (go - come);
        let turned = smooth(0.84, 0.98, t) * smooth(2.62, 2.45, t);
        p.yaw += 1.15 * s * turned;
        nods(p, 0.12, 0.10 * s, 0.0, turned);
        let lift = |x: f32| if x > 0.0 && x < 2.0 { bump(x.fract()) } else { 0.0 };
        let step = lift(there) + lift(back);
        p.at.y += 0.05 * step;
        p.roll += 0.06 * step * s;
        let foot = if there < 2.0 { there as usize % 2 } else { (back as usize + 1) % 2 };
        p.foot[foot].at.y += 0.10 * step;
        p.tail.x += 0.7 * osc(t, 4.0) * turned;
        // (The one on this side keeps out of the book.)
        wings(p, 0.0, -0.55 * turned);
        // It smells that before it knows it: its tuft stands up, its eyes come round.
        let smells = smooth(1.56, 1.66, t);
        face(p, &mien::CRAVING, -0.95 * s, -0.35, smells);
        p.head.y -= 0.55 * s * smells * turned;
        p.tuft -= Vec2::new(0.15, 0.20) * hold(t - 1.56, 0.35, 0.05, 0.15);
        c.score(was, t, &[(0.08, Thud, 1.7, 0.4), (1.20, Step, 1.3, 0.4), (1.48, Step, 1.2, 0.4), (1.52, Rustle, 1.4, 0.55), (1.60, Sniff, 1.3, 0.5), (2.12, Step, 1.3, 0.4), (2.40, Step, 1.2, 0.4)]);
        if t >= 0.08 && was < 0.08 {
            c.fx.pop(Bit::Puff, Vec2::new(0.30 * self.side, 0.04), c.rng);
        }
    }
}

/// One of its lines for that.
fn says_so(c: &mut Ctx, occasion: &str) {
    if let Some(k) = crate::acts::together::find("read") {
        says(c, k, occasion, 0);
    }
}

impl Act for Balk {
    fn name(&self) -> &'static str {
        "read.balk"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    /// It turns away without a word. (On its other side that would come from the owl.)
    fn wordless(&self) -> Option<f32> {
        (self.how == How::Cover).then_some(-self.side)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
            // (Where it goes there has to be room for two steps, and for what its belly thinks of that.)
            if self.how == How::Cover && c.free(-self.side) < c.free(self.side).min(3.5) {
                self.side = -self.side;
            }
            self.times = crate::acts::together::find("read").map_or(0, |k| c.memory.deeds[k].times);
        }
        let was = self.t;
        self.t += c.dt;
        match self.how {
            How::Roof => self.roof(c, was),
            How::Out => self.out(c, was),
            How::Cover => self.cover(c, was),
        }
        if self.t >= self.secs() { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.packs < 0.30
    }
    #[optimize(size)]
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        let there = |x: f32, y: [f32; 2]| at.x.abs() < x && (y[0]..y[1]).contains(&at.y);
        self.t > 0.1 && match self.how {
            How::Roof => there(0.85, [1.75, 2.55]),
            How::Out => there(0.75, [0.40, 1.50]),
            How::Cover => (at.x - 0.30 * self.side).abs() < 0.45 && (-0.2..0.75).contains(&at.y),
        }
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        self.wants(at, of)
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y + if self.how == How::Roof { 0.42 } else { 0.0 }
    }
    fn reach(&self) -> [Reach; 2] {
        // Out of sight it holds what it is behind.
        let grip = if self.how == How::Out { smooth(0.08, 0.24, self.t) * smooth(2.45, 2.30, self.t) } else { 0.0 };
        [1.0f32, -1.0].map(|s| Reach { to: vec3(0.60 * s, 0.72, 0.84), along: vec3(0.3 * s, 0.9, 0.3), out: vec3(0.3 * s, 0.1, 1.0), round: 0.0, grip })
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.how == How::Cover {
            super::ends::shadow(c, body, cam, &self.stands(), 0.8 * self.there().min(1.0) * (1.0 - smooth(0.0, 0.25, self.packs)));
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let gone = 1.0 - smooth(0.0, 0.28, self.packs);
        let k = self.there() * gone;
        if k <= 0.01 {
            return;
        }
        let t = self.t;
        let sized = |mut b: Book| {
            b.place = sized(&b.place, k);
            b
        };
        match self.how {
            How::Roof => {
                let crown = rig.hook(Hook::Crown);
                let (up, off) = (bump(part(1.98, 2.40, t)), smooth(2.02, 2.26, t));
                let on = put(Vec3::splat(1.32), turned(0.5 * PI - 0.12, 0.0, 0.05 * osc(t, 0.9)), vec3(0.0, 0.29, 0.10));
                let mut place = within(&crown, on);
                // It comes from behind, and there it goes again: over the head, not through it.
                place.translation += glam::Vec3A::new(0.0, 0.30 * (1.0 - part(0.04, 0.24, t)) + 0.34 * up - 1.6 * smooth(2.16, 2.46, t), -1.25 * off);
                let b = sized(Book { place, open: 0.56 + 0.10 * k!(t; 0.20 0, 0.27 1, 0.40 -0.5, 0.55 0), times: self.times, look: Vec2::ZERO, shut: [0.0; 2] });
                b.draw(rig, &cam.worn());
                // The loose page hangs over one eye. When the roof goes, it sails to the ground.
                let hangs = back_out(part(1.50, 1.68, t));
                let sails = part(2.04, 2.52, t);
                if t > 1.50 && sails < 1.0 {
                    let turn = turned(-0.10 - 1.4 * (1.0 - hangs) + 0.9 * sails, 0.0, (0.10 + 0.5 * osc(sails, 1.0)) * self.side + 0.06 * osc(t - 1.5, 2.6));
                    let mut at = within(&crown, put(Vec3::splat(1.20 * smooth(1.0, 0.75, sails).max(0.02) * gone), turn, vec3(0.34 * self.side, -0.28, 0.72)));
                    at.translation += glam::Vec3A::new((0.25 * sails + 0.10 * osc(sails, 1.0)) * self.side, -0.95 * sails * sails, 0.30 * sails);
                    popup::card(rig, Card::Sheet, &at, cam);
                }
            }
            How::Out => {
                // Before its face, the owl to us; it stays there when the head comes round the corner.
                let up = back_out(part(0.04, 0.26, t)) - 0.9 * smooth(2.22, 2.45, t);
                let look = [0.8 * self.side * hold(t - 1.42, 0.45, 0.06, 0.08), 0.0];
                let place = Book::at(vec3(0.0, lerp(0.55, 1.02, up), 1.02), turned(-0.10, PI, 0.0), 1.46, 0.16);
                sized(Book { place, open: 0.16, times: self.times, look: Vec2::from(look), shut: [hold(t - 1.90, 0.16, 0.05, 0.06); 2] }).draw(rig, cam);
            }
            How::Cover => {
                let b = sized(self.stands());
                b.draw(rig, cam);
                let peeps = smooth(1.50, 1.66, t);
                if peeps > 0.0 {
                    let corn = crate::props::food::Food::new(0);
                    let at = within(&b.place, put(Vec3::splat(0.40 + 0.45 * peeps), turned(0.0, 0.0, -0.12), vec3(0.0, 0.10 + 0.23 * back_out(peeps), 0.20)));
                    corn.draw(rig, &at, 0.0, cam);
                }
            }
        }
    }
}

impl Balk {
    /// The shut book beside its feet, half turned so that both can see the cover; from 1.5 s on it is open a little.
    #[optimize(size)]
    fn stands(&self) -> Book {
        let gap = 0.24 * back_out(part(1.48, 1.66, self.t));
        let open = CLOSED - gap;
        let s = self.side;
        Book { place: Book::at(vec3(0.30 * s, 0.375, 1.20), turned(-0.10, -0.5 * PI + 0.35 * s, 0.0), LARGE * 0.95, open), open, times: self.times, look: Vec2::ZERO, shut: [0.0; 2] }
    }
}
