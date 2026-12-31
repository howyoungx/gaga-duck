//! While it is small the tub is a sea. It turns its shell over, sits down in that, and is a captain: its feet are the oars. All the foam that
//! people heap on it makes the ship heavier; and in the end only its curl is left above the water. When it comes up again it is wearing the
//! ship on the wrong end. All of that lies over the bath as it is for everybody: how it is washed, and what
//! that is worth, does not know of it.
use super::{lerp, part, smooth, At, Bath, CUT, LANDS, WATER};
use crate::acts::keys::osc;
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::grow::body::{sits, CAP};
use crate::grow::Stage;
use crate::mien;
use crate::props::egg;
use crate::props::foam::{Ball, Heap};
use crate::rig::{Cam, Hook, Rig};
use crate::synth::Sound;
use crate::util::{bump, glide, hold, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI};

/// How wide the ship is and how flat, against the shell; and so high its edge is above the water when nobody has put anything on it.
const WIDE: Vec3 = Vec3::new(1.27, 0.74, 1.27);
const FREE: f32 = 0.36;
/// So much deeper it lies with every heap of foam.
const HEAP: f32 = 0.11;
/// It leans over so far at most.
const LEANS: f32 = 0.35;
/// So long it shows them its back when it has come up again.
const BACK: f32 = 1.9;

#[derive(Default)]
pub struct Boat {
    /// There is one at all: it is so small.
    pub small: bool,
    /// The shell: 0 on its head, 1 on the water. (In between it flies, and turns over.)
    on: f32,
    /// It has gone down, and sits on its behind now: so large it is there.
    sunk: bool,
    worn: f32,
    /// How deep it lies, and how it rocks.
    deep: f32,
    rocks: Wob,
    /// Seconds since it has come up again.
    up: Option<f32>,
    t: f32,
    heap: RefCell<Heap>,
}

impl Boat {
    fn edge(&self) -> f32 {
        WATER + FREE - self.deep + 0.05 * osc(self.t, 0.6) * self.on
    }
}

/// The last thing in every step, before all else gets to know how it stands.
#[optimize(size)]
pub fn floats(b: &mut Bath, c: &mut Ctx) {
    if !b.boat.small {
        // (It is asked once, when all of this begins.)
        if b.t > b.dt || c.memory.grow.stage() != Stage::Fluff {
            return;
        }
        b.boat.small = true;
        // No toe, and no lump of water: it has a ship.
        (b.knows, b.long) = (true, false);
    }
    let (at, u, dt) = (b.at, b.u, b.dt);
    let ends = matches!(at, At::End(_));
    let foam = b.turns as f32 + b.on.map_or(0.0, |f| if f.done { 0.0 } else { f.grown });
    let hand = b.hand.filter(|p| p.length() < 2.4).map_or(0.0, |_| b.moved.x);
    let q = &mut b.boat;
    q.t += dt;
    let flies = match at {
        At::Fetch => 0.0,
        At::Jump => part(0.02, LANDS - 0.04, u),
        _ => 1.0,
    };
    let was = std::mem::replace(&mut q.on, flies);
    if was < 0.98 && flies >= 0.98 {
        c.sound(Sound::Plop, 1.2, 0.5);
        q.rocks.v = 0.8;
    }
    q.rocks.v += (hand * 2.6).clamp(-0.5, 0.5);
    q.rocks.step(0.0, 0.6, 0.10, dt);
    q.rocks.x = q.rocks.x.clamp(-LEANS, LEANS);
    let p = &mut *c.pose;
    // Down with it; or it is all over. In any case it is not a ship any more.
    let under = p.at.y < -0.45;
    if !q.sunk && at != At::Jump && flies >= 1.0 && (under || ends) {
        q.sunk = true;
        for x in [-0.3, 0.0, 0.3] {
            c.fx.pop(Bit::Breath, vec2(x, 0.75), c.rng);
        }
    }
    if q.sunk && !ends && q.up.is_none() && !under && matches!(at, At::Slip(_) | At::Dive | At::Plays(_)) && p.at.y > -0.30 && q.worn > 0.5 {
        q.up = Some(0.0);
        for x in [-0.5, 0.0, 0.5] {
            c.fx.drop(vec2(x, 1.7), 0.05, c.rng);
        }
    }
    glide(&mut q.worn, q.sunk as u8 as f32, 0.06, dt);
    let afloat = if flies < 1.0 { smooth(0.80, 1.0, flies) } else { (1.0 - q.worn).max(0.0) };
    // What is on it weighs something; and what goes down with it, too.
    glide(&mut q.deep, HEAP * foam.min(2.0) - (p.at.y.min(0.0) * 1.05), 0.07, dt);
    if afloat > 0.02 {
        let edge = q.edge();
        p.at.y += afloat * (edge - WATER - 0.10).max(0.0).min(FREE);
        p.roll += q.rocks.x * afloat;
        p.at.x -= 0.25 * q.rocks.x * afloat;
        // Its feet hang over the edge, and row.
        // (Seen from the side they would be two sticks.)
        let afloat = afloat * smooth(0.8, 0.4, p.yaw.abs());
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            let rows = osc(q.t + 0.42 * i as f32, 1.2);
            let f = &mut p.foot[i];
            // (Not further out than the tub goes: that would hold them back.)
            f.at += vec3(0.08 * m, 0.52 + 0.06 * rows, 0.36) * afloat;
            f.pitch += (1.15 + 0.28 * rows) * afloat;
            f.yaw += 0.30 * afloat;
        }
        if at != At::Jump {
            b.cut = b.cut.max(lerp(CUT, edge - 0.03, afloat));
        }
    }
    // Only its curl is left, and that is under way: it does not come up where it has gone down.
    if let At::Slip(0) = at {
        let way = 0.34 * b.side;
        p.at.x += -way * smooth(0.9, 1.5, u) * smooth(5.2, 4.4, u) + way * 2.0 * smooth(1.9, 3.6, u) * smooth(5.2, 4.4, u);
    }
    if let Some(v) = &mut q.up {
        let before = *v;
        *v += dt;
        let v = *v;
        if v < BACK {
            // It looks the other way, and does not know yet what they see there.
            let back = smooth(0.0, 0.20, v) * smooth(BACK, BACK - 0.35, v);
            p.yaw += PI * back;
            let looks = hold(v - 0.55, 0.75, 0.15, 0.12);
            p.head.y += 0.95 * looks;
            p.head.x -= 0.10 * looks;
            p.tail.y += 0.4 * osc(v, 3.0) * back;
            p.hips.x += 0.05 * osc(v - 0.5, 3.0) * hold(v - 0.45, 0.8, 0.1, 0.1);
            mien::CURIOUS.on(p, back);
        }
        if v >= 0.62 && before < 0.62 {
            c.sound(Sound::Squeak, 1.5, 0.4);
        }
        if v >= 0.85 && before < 0.85 && b.at != At::Dive {
            b.both.recite(c, "small");
        }
    }
}

/// Where the shell is as a ship: turned over, on the water.
fn afloat(b: &Bath) -> Affine3A {
    let (q, vat) = (&b.boat, &b.vat);
    let flat = lerp(1.0, 0.45, smooth(0.25, 0.6, q.deep));
    Affine3A::from_scale_rotation_translation(WIDE * vec3(1.0, flat, 1.0), Quat::from_rotation_z(q.rocks.x) * Quat::from_rotation_x(PI), vat.at + vec3(b.pose.at.x * 0.5, q.edge(), 0.0))
}

#[optimize(size)]
pub fn props(b: &Bath, rig: &mut Rig, cam: &Cam) {
    let q = &b.boat;
    if !q.small {
        return;
    }
    let left = 1.0 - smooth(0.0, 0.18, b.gone);
    let cam = &if q.on < 1.0 || q.worn > 0.5 { cam.worn() } else { *cam };
    let size = |k: f32| Affine3A::from_scale(Vec3::splat(k.max(1e-3)));
    if q.on < 1.0 && b.tale.lid.is_none() {
        let hat = sits(rig, 0.0) * size(CAP);
        let to = afloat(b);
        let k = smooth(0.0, 1.0, q.on);
        let (_, turn, at) = hat.to_scale_rotation_translation();
        let (_, last, goal) = to.to_scale_rotation_translation();
        // Off its head, over, and there it lies before anybody sits in it.
        let place = Affine3A::from_scale_rotation_translation(
            Vec3::splat(CAP).lerp(WIDE, k) * left.max(1e-3),
            turn.slerp(last, smooth(0.1, 0.9, q.on)),
            at.lerp(goal, k) + vec3(0.0, 0.55, 0.9) * bump(q.on),
        );
        egg::cap(rig, &place, cam);
    } else if q.worn < 0.5 && q.on >= 1.0 {
        egg::cap(rig, &(afloat(b) * size(left * (1.0 - q.worn))), cam);
    } else if q.worn > 0.0 && q.on >= 1.0 && b.pose.at.y > -0.32 {
        // On its behind it fits as well as anywhere.
        let place = rig.beside(vec3(0.0, 0.70, -0.66)) * Affine3A::from_rotation_x(-FRAC_PI_2 - 0.25) * size(0.74 * left * q.worn);
        egg::cap(rig, &place, cam);
    }
    if let Some(v) = q.up.filter(|v| *v < BACK && b.at != At::Dive) {
        // And a heap of foam on its head: nobody has put it there.
        let grown = smooth(BACK, BACK - 0.3, v) * left;
        let top = rig.hook(Hook::Crown);
        let ball = |x: f32, y: f32, z: f32, r: f32| Ball { at: top.transform_point3(vec3(x, y, z)), r, grown };
        q.heap.borrow_mut().draw(rig, &[ball(0.0, 0.02, 0.0, 0.24), ball(0.22, -0.05, 0.06, 0.16), ball(-0.21, -0.04, 0.04, 0.17), ball(0.04, 0.22, 0.0, 0.15)], cam);
    }
}
