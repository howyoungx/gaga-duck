//! Who the foam makes of it, by where people rub; and what each of them does as soon as it is complete.
use super::*;

/// By their numbers: what foam.rs has, and what is only put together here. On the first days there are the first three; each day on which
/// they give it a bath one more comes.
pub const BEARD: usize = 0;
pub const MANE: usize = 1;
pub const HAT: usize = 2;
/// Its belly is rubbed: there is nobody like that. It is only tickled.
pub const NOBODY: usize = 3;
/// A string of pearls around its neck; a trunk; two long ears.
pub const PEARLS: usize = 4;
pub const TRUNK: usize = 5;
pub const EARS: usize = 6;

/// Who that is going to be, when they rub at this place (as it is seen). `step`: how many days they have done this already.
#[optimize(size)]
pub fn there(at: Vec2, squash: f32, step: u32) -> usize {
    let y = at.y / squash.max(0.5);
    let x = at.x.abs();
    match () {
        _ if y < 0.82 => if step >= 1 { PEARLS } else { NOBODY },
        _ if step >= 3 && y > 1.52 && x > 0.30 => EARS,
        _ if y > 1.50 && x < 0.62 => HAT,
        _ if step >= 2 && x < 0.24 && (1.02..1.30).contains(&y) => TRUNK,
        _ if x > 0.46 => MANE,
        _ => BEARD,
    }
}

/// The balls of those that are made here: where on the duck at rest, how large; and from when on they grow.
#[optimize(size)]
fn own(who: usize, rig: &Rig, how: &How) -> Vec<Ball> {
    let ball = |place: &Affine3A, at: Vec3, r: f32, from: f32| {
        // It falls off, and gets smaller on the way.
        let at = place.transform_point3(at) + vec3(how.askew * (at.y - 0.6).max(0.1), -0.7 * how.slid * how.slid, 0.10 * how.slid);
        how.floats(Ball { at, r, grown: smooth(from, from + 0.40, how.grown) * smooth(1.0, 0.5, how.slid) })
    };
    match who {
        PEARLS => {
            let place = rig.beside(Vec3::ZERO);
            (0..9).map(|i| {
                let a = (i as f32 - 4.0) * 0.29;
                let turn = [4, 3, 5, 2, 6, 1, 7, 0, 8].iter().position(|k| *k == i).unwrap_or(0);
                ball(&place, vec3(0.66 * a.sin(), 0.80 - 0.10 * a.cos(), 0.17 + 0.72 * a.cos()), if i == 4 { 0.085 } else { 0.068 }, 0.07 * turn as f32)
            }).collect()
        }
        TRUNK => {
            // From its beak down, and its end curls up.
            let place = rig.hook(crate::rig::Hook::Beak);
            [(0.0, 0.03, 0.10, 0.115), (0.02, -0.12, 0.15, 0.105), (0.05, -0.26, 0.17, 0.095), (0.11, -0.38, 0.18, 0.088), (0.21, -0.45, 0.19, 0.080), (0.31, -0.42, 0.20, 0.074), (0.36, -0.32, 0.20, 0.070)]
                .iter().enumerate().map(|(i, (x, y, z, r))| ball(&place, vec3(*x, *y, *z), *r, 0.10 * i as f32)).collect()
        }
        _ => {
            let place = rig.snug(crate::rig::Hook::Crown);
            let rest = rig.rest(crate::rig::Hook::Crown);
            (0..10).map(|i| {
                let (m, k) = ([1.0, -1.0][i % 2], (i / 2) as f32);
                ball(&place, vec3(m * (0.34 + 0.045 * k), 1.80 + 0.135 * k, 0.02) - rest, [0.125, 0.130, 0.125, 0.110, 0.085][i / 2], 0.12 * k)
            }).collect()
        }
    }
}

#[optimize(size)]
pub fn draw(who: usize, rig: &mut Rig, how: &How, heap: &mut Heap, cam: &Cam) {
    match who {
        BEARD => foam::beard(rig, how, cam),
        MANE => foam::mane(rig, how, cam),
        HAT => foam::hat(rig, how, cam),
        NOBODY => {}
        _ if how.grown > 0.0 && how.slid < 1.0 => {
            let balls = own(who, rig, how);
            heap.draw(rig, &balls, cam);
        }
        _ => {}
    }
}

/// How long it is that, if nobody interrupts.
const LONG: [f32; 7] = [2.4, 2.6, 2.5, 1.7, 2.2, 2.4, 2.2];

/// Now it is that one, body and soul. Returns for how long.
#[optimize(size)]
pub fn plays(b: &mut Bath, c: &mut Ctx, who: usize) -> f32 {
    let t = b.u;
    let p = &mut *c.pose;
    Bath::sits(p, b.t);
    match who {
        BEARD => {
            // A very old one. It leans back and looks at its beard; it would like to stroke that, but its wing only gets to the edge.
            let on = hold(t, LONG[0], 0.25, 0.20);
            p.lean.x += 0.10 * on;
            p.head.x += 0.10 * on;
            p.squash *= 1.0 - 0.05 * on;
            face(p, &mien::SLEEPY, 0.0, -0.4, on);
            mien::SQUINT.on(p, hold(t - 0.45, 0.75, 0.10, 0.10));
            let strokes = hold(t - 0.30, 1.05, 0.18, 0.15);
            p.wing[0].raise = lerp(p.wing[0].raise, 0.95 + 0.16 * osc(t, 1.7), strokes);
            p.wing[0].swing = lerp(p.wing[0].swing, 1.55, strokes);
            p.head.z += 0.09 * strokes;
            // It coughs: that is the foam.
            let coughs = [1.42, 1.66].iter().map(|at| hold(t - at, 0.18, 0.06, 0.10)).fold(0.0, f32::max);
            p.squash *= 1.0 - 0.06 * coughs;
            p.head.x -= 0.16 * coughs;
            p.beak = p.beak.max(0.55 * coughs);
            mien::TICKLED.shut().on(p, coughs);
            face(p, &mien::SMILE, 0.0, 0.1, smooth(1.95, 2.10, t));
            for at in [1.42, 1.66] {
                if b.now(at) {
                    c.sound(Sound::Muffled, 0.75, 0.6);
                    c.fx.pop(Bit::Crumb(0xF4FBFD), vec2(0.12, 0.86), c.rng);
                    c.fx.pop(Bit::Crumb(0xF4FBFD), vec2(-0.10, 0.84), c.rng);
                    b.askew.v += 1.1 * c.rng.sign();
                }
            }
        }
        MANE => {
            // All the air there is; all the teeth there are not; and then that.
            let air = smooth(0.12, 0.62, t) * smooth(ROARS + 0.10, ROARS, t);
            let roars = hold(t - ROARS, 0.92, 0.05, 0.14);
            p.squash *= 1.0 + 0.10 * air - 0.05 * roars;
            p.breath = p.breath.max(air);
            p.cheek = p.cheek.map(|x| x.max(0.5 * air));
            p.head.x += 0.16 * air + 0.03 * roars;
            wings(p, 0.9 + 0.45 * roars + 0.15 * air, 0.6 - 0.5 * roars);
            for (w, m) in p.wing.iter_mut().zip([1.0, -1.0]) {
                w.twist += 0.3 * m * roars;
            }
            face(p, &mien::HUFFY.shut(), 0.0, 0.0, smooth(0.10, 0.22, t) * smooth(ROARS + 1.02, ROARS + 0.92, t));
            p.cheek = p.cheek.map(|x| x * (1.0 - roars));
            p.beak = p.beak.max(1.0 * roars);
            p.at.y += 0.012 * osc(t, 13.0) * roars;
            // Was that it? It listens to that itself; and looks round whether somebody has run away.
            let after = t - ROARS - 0.95;
            face(p, &mien::SURPRISED.shut(), 0.0, 0.2, hold(after, 0.36, 0.05, 0.08));
            face(p, &mien::SMUG, 0.0, 0.05, smooth(0.34, 0.46, after));
            p.tail.x += 0.5 * osc(t, 3.0) * smooth(0.34, 0.46, after);
            if b.now(0.14) {
                c.sound(Sound::Stretch, 0.6, 0.4);
            }
            if b.now(ROARS + 0.02) {
                c.sound(Sound::Peep, 1.05, 0.95);
                c.soft.bounce(1.0);
                // Its own breath blows its mane out of shape; and that comes out to both sides, or nobody would see its face.
                b.askew.v += 4.4 * b.side;
                for m in [1.0, -1.0] {
                    c.fx.blow(vec2(0.34 * m, 0.98), vec2(2.3 * m, -0.55), 0.75, c.rng);
                    c.fx.pop(Bit::Crumb(0xF4FBFD), vec2(0.62 * m, 0.80), c.rng);
                }
            }
        }
        HAT => {
            // A king looks down on people, also on those that are above him.
            let on = hold(t, LONG[2], 0.28, 0.18);
            face(p, &mien::SMUG, 0.0, -0.75, on);
            p.head.x += 0.30 * on;
            p.squash *= 1.0 + 0.05 * on;
            p.head.y += 0.22 * osc(t - 0.4, 0.42) * on;
            // It is gracious, too.
            let nods = hold(t - 0.75, 0.90, 0.15, 0.20);
            p.wing[0].raise += (0.55 + 0.22 * osc(t, 1.9)) * nods;
            p.wing[0].swing -= 0.35 * nods;
            // Something under the hat would like to be seen, too.
            let knocks = [1.62, 1.86, 2.02].iter().map(|at| bump(part(*at, at + 0.14, t))).sum::<f32>();
            b.askew.v += 0.35 * knocks * osc(t, 4.0);
            p.crane.y += 0.030 * knocks;
            let feels = hold(t - 1.62, 0.70, 0.06, 0.12);
            face(p, &mien::SQUINT, 0.0, 1.0, feels);
            for at in [1.62, 1.86, 2.02] {
                if b.now(at) {
                    c.sound(Sound::Tick, 0.8, 0.35);
                    c.soft.kick(Node::Tuft, vec3(0.0, 2.5, 0.0));
                }
            }
            if b.now(0.30) {
                c.sound(Sound::Proud, 1.0, 0.4);
            }
        }
        PEARLS => {
            // A lady. She turns her head from side to side, or nobody would see them.
            let on = hold(t, LONG[4], 0.25, 0.18);
            face(p, &mien::SMUG, 0.75 * osc(t, 0.45), 0.25, on);
            p.head += vec3(0.14, 0.42 * osc(t, 0.45), 0.10 * osc(t, 0.45)) * on;
            p.squash *= 1.0 + 0.07 * on;
            p.wing[1].raise += 0.55 * hold(t - 0.6, 1.0, 0.2, 0.2);
            if b.now(0.25) {
                c.sound(Sound::Ding, 1.5, 0.25);
            }
        }
        TRUNK => {
            let lifts = hold(t - 0.45, 1.25, 0.25, 0.25);
            mien::SQUINT.on(p, hold(t, 0.55, 0.12, 0.08));
            mien::HAPPY.shut().on(p, lifts);
            p.head.x += 0.34 * lifts;
            p.cheek = p.cheek.map(|x| x.max(0.55 * lifts));
            p.hips.x += 0.05 * osc(t, 1.4) * lifts;
            b.askew.v += 0.10 * osc(t, 1.4) * lifts;
            if b.now(0.62) {
                c.sound(Sound::Muffled, 0.55, 0.8);
                c.sound(Sound::Ga, 0.6, 0.4);
                for x in [-0.2, 0.0, 0.2] {
                    c.fx.drop(vec2(0.3 + x, 1.0 + x.abs()), 0.3, c.rng);
                }
            }
        }
        EARS => {
            let hops = [0.35, 0.80, 1.25].iter().map(|at| bump(part(*at, at + 0.30, t))).sum::<f32>();
            p.at.y += 0.13 * hops;
            p.squash *= 1.0 + 0.06 * hops;
            face(p, &mien::CURIOUS, 0.0, 0.1, hold(t, LONG[6], 0.15, 0.2));
            p.face.purse = p.face.purse.max(0.7 * osc(t, 5.0).abs());
            for at in [0.62, 1.07, 1.52] {
                if b.now(at) {
                    c.sound(Sound::Plop, 1.3, 0.4);
                    c.soft.bounce(-1.5);
                    (b.ripple, b.askew.v) = (0.0, b.askew.v + 0.8);
                }
            }
        }
        _ => {
            // It cannot hold out any longer. It has become nobody at all.
            let laughs = hold(t, 1.15, 0.05, 0.20);
            mien::LAUGH.on(p, laughs);
            p.squash *= 1.0 + 0.05 * osc(t, 5.2) * laughs;
            p.hips.x += 0.05 * osc(t, 2.6) * laughs;
            p.wing.iter_mut().for_each(|w| w.raise += 0.35 * laughs);
            mien::SPEECHLESS.on(p, smooth(1.15, 1.25, t));
            if b.now(0.04) {
                c.sound(Sound::Chuckle, 1.1, 0.8);
                b.suds = b.suds.max(0.75);
            }
        }
    }
    // (Without people there is no one to tell it to.)
    if b.hands {
        let words = match who {
            BEARD => Some((0.40, "beard")),
            MANE => Some((ROARS + 0.10, "mane")),
            HAT => Some((0.50, "hat")),
            _ => None,
        };
        if let Some((at, occasion)) = words {
            if b.now(at) {
                b.both.recite(c, occasion);
            }
        }
    }
    LONG[who]
}
/// When the lion has breathed in.
const ROARS: f32 = 0.72;
