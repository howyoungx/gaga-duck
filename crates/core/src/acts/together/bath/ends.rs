//! How a bath ends: the tub comes along, it dries itself, the foam carries it up; and once in a while it washes somebody out of itself.
use super::*;
use crate::hand::LIFT;
use crate::props::tub::SKIRT;

/// What an ending has to remember, and other scenes that need a word on the side.
#[derive(Default)]
pub struct Tale {
    /// It has talked back with the tub on its head: from there it takes it. How that sits there, as long as it is on; and how far up in
    /// there the duck is drawn.
    pub from: Option<Vat>,
    pub lid: Option<super::aside::Lid>,
    pub under: Option<f32>,
    /// How far it has lifted that off (0 to 1). They have knocked at it, and once more; it had said by then that nobody is there; and
    /// when it came out (`aside::answers`).
    pub off: f32,
    pub knocked: bool,
    pub again: bool,
    pub told: bool,
    pub out: Option<f32>,
    /// It is under water, and people have it by its tuft since they pressed here; so many seconds after it began to sink they had pulled
    /// it out.
    pub grip: Option<Vec2>,
    pub pulled: Option<f32>,
    /// The hill under it, or the other one beside it: how much of it there is, and where that has got to.
    heap: f32,
    other: Option<Other>,
    gift: Option<Gift>,
    /// They have had their crown.
    pub crowned: bool,
    /// It cannot reach the top of its own head, and asks: so far the sponge goes ahead there (0 to 1).
    pub asks: f32,
    /// It was a king when the other one came off it: that one takes the crown along.
    hat: bool,
    pub tug: Tug,
}
/// The sponge has gone, a hand is still there where that was, and draws. That does not lift the duck out of its tub: it holds on to the
/// brim with both wings, and tub and all lean over a little. Meanwhile the ending waits.
#[derive(Default)]
pub struct Tug {
    /// Where the sponge was when it went.
    went: Vec2,
    /// For how long they have been at it, as long as they are; and how far they have drawn from where they took hold.
    t: Option<f32>,
    by: Vec2,
    /// How far it leans over (radians, to the left of the picture), and how firmly its wings hold the brim (0 to 1).
    lean: Wob,
    grip: f32,
    /// How much of its time the ending stands still (0 to 1).
    waits: f32,
    /// How long ago it has said something about that.
    told: Option<f32>,
}
/// Foam on the tip of somebody's pointer: for how long already, for how long at all; a tuft that hangs there, or a crown.
#[derive(Clone, Copy)]
struct Gift {
    at: Vec2,
    t: f32,
    long: f32,
    crown: bool,
}
#[derive(Clone, Copy)]
struct Other {
    at: Vec3,
    squash: f32,
    /// Its eyes are open; it bows its head.
    eyes: f32,
    nod: f32,
    left: f32,
    /// How much of a crown it has, and how far that is on its way from the duck's head to its own (0 to 1).
    hat: (f32, f32),
}

#[optimize(size)]
pub fn room(how: &str) -> Room {
    match how {
        "tower" => Room { left: 1.62, right: 1.62, up: 3.10, down: 0.50 },
        "double" => Room { left: 2.10, right: 2.10, up: 2.75, down: 0.50 },
        _ => Room { left: 1.75, right: 1.75, up: 2.75, down: 0.50 },
    }
}

#[optimize(size)]
pub fn step(b: &mut Bath, c: &mut Ctx, how: &'static str) {
    match how {
        "skirt" => skirts(b, c),
        "fluff" => fluffs(b, c),
        "tower" => towers(b, c),
        _ => doubles(b, c),
    }
}
/// It has jumped out of the tub, and the tub gets out of its way behind it. `t`: seconds since that began; it takes `OUT`.
const OUT: f32 = 0.62;
#[optimize(size)]
fn leaves(b: &mut Bath, c: &mut Ctx, t: f32) {
    let k = part(0.12, OUT, t);
    let p = &mut *c.pose;
    p.squash *= 1.0 - 0.14 * hold(t, 0.16, 0.10, 0.05) + 0.10 * bump(k) - 0.13 * hold(t - OUT, 0.26, 0.04, 0.2);
    p.at.y += 4.0 * 0.95 * k * (1.0 - k);
    wings(p, 1.3 * bump(k) + 0.9 * (1.0 - smooth(0.0, 0.2, t)), 0.6 * (1.0 - smooth(0.0, 0.2, t)));
    if t < 0.0 {
        return;
    }
    b.vat = Vat::goes(part(0.26, OUT + 0.35, t));
    b.cut = if k < 0.5 { lerp(CUT, 0.10, smooth(0.10, 0.4, k)) } else { f32::MIN };
    b.full = b.full.min(WATER * (1.0 - smooth(0.20, 0.40, t)));
    b.suds = b.suds.min(1.0 - smooth(0.12, 0.45, t));
    let dt = b.dt;
    let at = |x: f32| t >= x && t - dt < x;
    if at(0.12) {
        c.sound(Sound::Whoosh, 1.2, 0.4);
        c.sound(Sound::Plop, 0.8, 0.5);
        b.splash(c, 6);
    }
    if at(OUT) {
        c.sound(Sound::Thud, 1.1, 0.5);
        c.sound(Sound::Slide, 0.9, 0.35);
        c.soft.bounce(-2.0);
    }
}
/// The sponge goes home.
pub fn goes_home(b: &mut Bath) {
    b.tale.tug.went = seen(b.bar.0);
    b.sponge = Sponge::Gone;
}
/// So far (as many times as elsewhere) they have to draw there until it does come along. That is so until the end, also where it is out of
/// the tub by then: whoever has rubbed for half a minute reaches there without thinking.
const FIRM: f32 = 2.0;
/// So far it leans over at most (radians), and so long it takes until what it has said about that is read.
const LEAN: f32 = 0.085;
const READ: f32 = 1.8;
/// They draw at it where the sponge has been, and not so far yet that it comes along (`Act::lifts`).
pub fn holds_on(b: &Bath) -> bool {
    b.tale.tug.t.is_some() && b.tale.tug.by.length() < FIRM * LIFT
}
/// So much of its time an ending goes on.
pub fn goes_on(b: &Bath) -> f32 {
    1.0 - b.tale.tug.waits
}
/// The tub that is around it, as long as there is one. (Nobody takes hold of it in the last moment of that: until its ending waits a little
/// time goes by.)
fn around(b: &Bath) -> Option<tub::Cut> {
    let u = b.u + if b.tale.tug.grip > 0.0 { 0.0 } else { 0.15 };
    match b.at {
        At::End("skirt") if u < DOWN => Some(if b.worn { SKIRT } else { TUB }),
        At::End("tower") if u < GROUND => Some(TUB),
        At::Yours => Some(TUB),
        _ => None,
    }
}
#[optimize(size)]
pub fn tugs(b: &mut Bath, c: &mut Ctx) {
    let tub = around(b);
    // Fingers that hold it, or a press that was still meant for the sponge.
    let fingers = c.hand.hold.filter(|h| !h.lifted).map(|h| (vec2(h.from.x - h.spot.x, h.spot.y - h.from.y) / c.unit, h.time, c.hand.drawn(c.spot, c.unit)));
    let fingers = fingers.or(b.press.map(|(from, time, _)| (from, time, b.hand.map_or(Vec2::ZERO, |p| p - from))));
    let late = b.sponge == Sponge::Gone && matches!(b.at, At::End(_) | At::Yours);
    let there = |p: Vec2| p.distance(seen(BRIM.0)) < GRASP || p.distance(b.tale.tug.went) < GRASP;
    let theirs = fingers.filter(|(from, time, _)| b.tale.tug.t.is_some() || late && *time < b.missed && there(*from));
    let was = b.tale.tug.t.is_some();
    let (full, ripple) = (b.full > 0.2, &mut b.ripple);
    let g = &mut b.tale.tug;
    let sat = g.grip == 0.0 && g.lean.x == 0.0;
    g.t = theirs.map(|_| g.t.unwrap_or(0.0) + c.dt);
    g.by = theirs.map_or(Vec2::ZERO, |h| h.2);
    if let Some(t) = &mut g.told {
        *t += c.dt;
    }
    let far = g.by.length();
    let draws = tub.is_some() && theirs.is_some() && far > 0.12;
    g.lean.step(if draws { -LEAN * crate::hand::give(g.by, 1.0).x } else { 0.0 }, 2.6, 0.42, c.dt);
    glide(&mut g.grip, if draws { 1.0 } else { 0.0 }, 0.05, c.dt);
    let rests = g.lean.x.abs() < 0.004 && g.lean.v.abs() < 0.03 && g.grip < 0.02;
    if rests && !draws {
        (g.lean, g.grip) = Default::default();
    }
    let Some(tub) = tub else {
        glide(&mut g.waits, 0.0, 0.03, c.dt);
        return;
    };
    // (Not while it is in the air, and not in the middle of a step.)
    let stands = !matches!(b.at, At::End("skirt")) || b.u < UP - 0.08 || b.u > UP + 0.44 && STEPS.iter().all(|at| !(at - 0.06..at + 0.34).contains(&b.u));
    let waits = (draws || !rests || g.told.is_some_and(|t| t < READ)) && stands;
    glide(&mut g.waits, if waits { 1.0 } else { 0.0 }, 0.03, c.dt);
    if waits && g.waits > 0.97 {
        g.waits = 1.0;
    } else if !waits && g.waits < 0.03 {
        g.waits = 0.0;
    }
    if was && theirs.is_none() && g.lean.x.abs() > 0.02 {
        // Back it goes.
        c.sound(Sound::Thud, 1.3, 0.35);
        c.soft.bounce(-0.9);
        if full {
            *ripple = 0.0;
        }
    }
    if sat && !draws && g.told.is_none_or(|t| t > READ) {
        return;
    }
    let (lean, grip, by, told) = (g.lean.x, g.grip, g.by, g.told);
    // It leans over the edge of its bottom.
    let up = TUB.foot * lean.sin().abs();
    let vat = if matches!(b.at, At::End("skirt")) { b.vat } else { Vat::HERE };
    b.vat = Vat { at: vat.at + Vec3::Y * up, lean: vat.lean + lean, ..vat };
    if b.cut > f32::MIN {
        b.cut += up;
    }
    let p = &mut *c.pose;
    // (Up on its hill it holds on to that, as far down as its wings get.)
    let high = if b.worn { 0.0 } else { 0.55 * p.at.y };
    p.roll += lean;
    p.at.y += up;
    let side = (by.x * 1.6).clamp(-1.0, 1.0) * grip;
    p.hips.x -= 0.05 * side;
    p.head.z += 0.10 * side;
    face(p, &mien::HUFFY, 0.7 * side, (by.y * 1.2).clamp(-0.8, 0.8), grip);
    if let Some(t) = told {
        face(p, &mien::SMUG, 0.0, 0.05, hold(t - 0.30, READ - 0.30, 0.12, 0.20));
    }
    let own = c.hand.hold.map(|h| h.region);
    let place = b.vat.place();
    for (i, m) in [1.0, -1.0].into_iter().enumerate() {
        if own == Some([Region::WingL, Region::WingR][i]) {
            continue;
        }
        let a: f32 = 0.92 * m;
        let out = vec3(a.sin(), 0.0, a.cos());
        let to = place.transform_point3(out * (tub.mouth + 0.07) + Vec3::Y * (tub.high - 0.07)) + Vec3::Y * high;
        b.reach[i] = Reach { to, along: vec3(0.25 * out.x, -1.0, 0.25 * out.z), out: vec3(out.x, 0.25, out.z), round: 0.35, grip };
    }
    if draws && far > 0.35 && told.is_none() && c.bubble.free() && b.both.recite(c, "off") {
        b.tale.tug.told = Some(0.0);
        c.sound(Sound::Ga, 0.92, 0.5);
    }
}
/// The last word of a scene: it glows, and that is the end.
#[optimize(size)]
fn done(b: &mut Bath, c: &mut Ctx, at: f32) {
    let t = b.u - at;
    if t > 0.0 {
        face(p_of(c), &mien::SMILE, 0.0, 0.0, smooth(0.0, 0.15, t));
        if b.now(at) || b.both.bare() {
            b.both.mark(c);
        }
        if t > 0.45 {
            b.over = true;
        }
    }
}

/// When the tub comes off the ground with it, when it steps out as if to a ball, and when the tub comes off again.
const UP: f32 = 0.30;
const STEPS: [f32; 4] = [2.45, 2.95, 3.45, 3.95];
const DOWN: f32 = 4.55;
/// How far its trunk follows somebody who draws at it (1: as ever). In its skirt there is hardly any room for that: it would come out through
/// the wood.
pub fn room_in_skirt(b: &Bath) -> f32 {
    let on = if matches!(b.at, At::End("skirt")) { smooth(UP, UP + 0.3, b.u) * (1.0 - smooth(DOWN, DOWN + 0.3, b.u)) } else { 0.0 };
    1.0 - 0.8 * on
}
/// It gets up, and the tub gets up with it. It is stuck. Very well: then that is a gown.
#[optimize(size)]
fn skirts(b: &mut Bath, c: &mut Ctx) {
    let t = b.u;
    let up = smooth(UP, UP + 0.30, t);
    let falls = part(DOWN, DOWN + 0.16, t);
    // (Until then it is the tub it has been, with water and foam in it.)
    b.worn = t >= UP;
    b.cut = if t < UP + 0.30 { CUT * (1.0 - up) } else { f32::MIN };
    b.full = WATER * (1.0 - smooth(UP, UP + 0.1, t));
    b.wet *= (-1.5 * b.dt).exp();
    b.suds = b.suds.min(1.0 - smooth(0.0, 0.35, t));
    let p = &mut *c.pose;
    // It draws, and draws; there it is, and has something on.
    p.squash *= 0.95 - 0.09 * hold(t, UP + 0.02, 0.18, 0.08) + 0.10 * hold(t - UP, 0.35, 0.08, 0.2) + 0.05 * up;
    p.at.y += 0.16 * bump(part(UP, UP + 0.42, t));
    let on = smooth(UP, UP + 0.2, t) * (1.0 - falls);
    wings(p, lerp(0.9, 0.85, on), 0.6);
    // It looks down at itself, left and right. That is not to be borne! For the length of one breath.
    let looks = hold(t - 0.85, 0.95, 0.12, 0.10);
    let side = k!(t; 0.95 -1.0, 1.20 -1.0, 1.40 1.0, 1.70 1.0);
    face(p, &mien::SURPRISED.shut(), 0.6 * side, -0.9, looks);
    p.head += vec3(-0.26, 0.24 * side, 0.0) * looks;
    p.hips.x += 0.05 * osc(t - 0.95, 3.2) * looks;
    let cross = hold(t - 1.80, 0.50, 0.08, 0.10);
    face(p, &mien::HUFFY, 0.0, 0.0, cross);
    // And then it lifts the hem, and walks: as if to a ball.
    let gown = hold(t - 2.28, DOWN - 2.28, 0.22, 0.10);
    face(p, &mien::SMUG, 0.0, 0.10, gown);
    let s = b.side;
    let steps = k!(t; 2.45 0.0, 2.85 1.0, 3.05 1.0, 3.50 -1.0, 3.75 -1.0, 4.10 0.0);
    p.yaw += 0.55 * steps * s * gown;
    p.roll += 0.09 * osc((t - 2.45) / 1.05, 1.0) * s * gown;
    p.at.x += 0.22 * steps * s * gown;
    p.head.x += 0.20 * gown;
    p.head.y -= 0.40 * steps * s * gown;
    p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.18 * gown, w.swing + 0.15 * gown));
    for (i, at) in STEPS.into_iter().enumerate() {
        let k = bump(part(at, at + 0.34, t));
        c.pose.foot[i % 2].at += vec3(0.0, 0.10, 0.10) * k;
        c.pose.at.y += 0.035 * k;
        if b.now(at + 0.32) {
            c.sound(Sound::Step, 0.9 + 0.1 * (i % 2) as f32, 0.4);
        }
    }
    let p = p_of(c);
    // Off it comes.
    p.at.y += 0.13 * bump(part(DOWN + 0.02, DOWN + 0.30, t));
    p.squash *= 1.0 + 0.06 * hold(t - DOWN, 0.22, 0.03, 0.15);
    face(p, &mien::STARTLED.shut(), 0.0, -0.9, hold(t - DOWN, 0.75, 0.03, 0.08));
    p.head.x -= 0.28 * hold(t - DOWN - 0.10, 0.62, 0.10, 0.10);
    face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(DOWN + 0.70, DOWN + 0.80, t));
    // (Where the skirt is, is written down for the picture.)
    let place = vec3(p.at.x, 0.20 * (1.0 - falls * falls) * up + p.at.y * (1.0 - falls), 0.0);
    let away = part(DOWN + 1.15, DOWN + 1.75, t);
    b.vat = Vat { at: place, turn: p.yaw * (1.0 - falls), lean: p.roll * (1.0 - falls), tip: 0.0, size: 1.0 };
    if t > DOWN + 0.16 {
        // It steps over the brim, and that is that.
        b.vat = Vat { at: place * vec3(1.0, 0.0, 1.0), size: 1.0, ..Vat::HERE };
    }
    if away > 0.0 {
        let k = away;
        p.at.y += 4.0 * 0.75 * k * (1.0 - k);
        b.vat = Vat::goes(part(0.18, 1.0, k));
    }
    if b.now(0.05) {
        c.sound(Sound::Stretch, 0.7, 0.4);
    }
    if b.now(UP) {
        c.sound(Sound::Pop, 0.6, 0.7);
        c.soft.bounce(2.2);
    }
    // The water runs out below.
    for i in 0..7 {
        if b.now(UP + 0.05 + 0.07 * i as f32) {
            for x in [0.62, -0.45, 0.1] {
                c.fx.drop(vec2(x + 0.1 * (i % 3) as f32 - 0.1, 0.20), 0.0, c.rng);
            }
            if i % 2 == 0 {
                c.sound(Sound::Plop, 1.0 + 0.1 * i as f32, 0.4);
            }
        }
    }
    if b.now(2.62) {
        b.both.say(c, "skirt");
    }
    if b.now(DOWN) {
        c.sound(Sound::Pop, 0.8, 0.8);
    }
    if b.now(DOWN + 0.16) {
        c.sound(Sound::Thud, 0.8, 0.8);
        c.soft.bounce(-1.5);
        if b.on.is_some() {
            b.washes(c);
        }
    }
    if b.now(DOWN + 1.75) {
        c.sound(Sound::Step, 0.9, 0.5);
        c.soft.bounce(-1.2);
    }
    done(b, c, DOWN + 1.80);
}
pub fn skirt(b: &Bath, rig: &mut Rig, cam: &Cam) {
    if b.vat.size > 0.02 {
        // (What fingers draw out of its trunk swells behind the wood, as long as it stands in there: that has no holes.)
        let drawn = smooth(0.0, 0.15, b.drawn) * (1.0 - smooth(DOWN + 1.0, DOWN + 1.15, b.u));
        if drawn > 0.0 {
            let into = b.vat.place().inverse();
            rig.rests(cam, &|part, p| {
                let q = into.transform_point3(p);
                let wall = lerp(SKIRT.foot, SKIRT.mouth, (q.y / SKIRT.high).clamp(0.0, 1.0)) - THICK - 0.02;
                let behind = (wall * wall - q.x * q.x).max(0.0).sqrt() - 0.25;
                let near = if part == Part::Skin && q.y < SKIRT.high { p.z + (behind - q.z).min(0.0) * drawn } else { f32::MAX };
                (f32::MIN, p, 0.0, near)
            });
        }
        // In its first moment it is as high and as slim as the tub was: that comes off its bottom with a jerk.
        let was = vec3(0.97, 1.22, 0.97).lerp(Vec3::ONE, back_out(part(UP, UP + 0.16, b.u)));
        b.skirt.get_or_init(|| Tub::new(SKIRT)).draw(rig, &(b.vat.place() * Affine3A::from_scale(was)), true, cam);
    }
}

/// It shakes itself dry, and then it is a ball.
#[optimize(size)]
fn fluffs(b: &mut Bath, c: &mut Ctx) {
    let t = b.u;
    const SHAKES: f32 = 0.85;
    const POOF: f32 = SHAKES + 1.25;
    const FLAT: f32 = POOF + 2.60;
    leaves(b, c, t);
    let shakes = hold(t - SHAKES, 1.20, 0.10, 0.15);
    // Its plumage stands on end all over: it is a ball, and there are no feet under it any more. Slowly that lies down again.
    let round = smooth(POOF, POOF + 0.07, t) * (1.0 - smooth(FLAT, FLAT + 0.95, t));
    c.soft.ball = round;
    c.soft.puff = 0.5 * round;
    // (So far it reaches to both sides when it rolls over; at the edge of the screen it does that further in.)
    const WIDE: f32 = 1.52;
    let push = (WIDE - c.free(-1.0)).max(0.0) - (WIDE - c.free(1.0)).max(0.0);
    let p = &mut *c.pose;
    p.at.x += push * round;
    p.at.y -= 0.14 * round;
    for f in &mut p.foot {
        f.at += Rig::just(vec3(0.0, 0.42, -0.10) * smooth(0.0, 0.6, round));
    }
    p.yaw += 0.42 * osc(t - SHAKES, 5.0) * shakes;
    p.head.y -= 0.35 * osc(t - SHAKES - 0.04, 5.0) * shakes;
    p.hips.x += 0.04 * osc(t - SHAKES, 5.0) * shakes;
    mien::TICKLED.shut().on(p, shakes);
    wings(p, p.wing[0].raise.max(0.6 * shakes + 1.0 * round), 0.0);
    face(p, &mien::SURPRISED.shut(), 0.0, 0.0, hold(t - POOF, 0.70, 0.04, 0.10));
    // Are there feet down there? It rolls over to the left, it rolls over to the right: it is a ball, and swings back.
    let seeks = hold(t - POOF - 0.70, 1.60, 0.12, 0.15);
    let side = k!(t - POOF; 0.70 0.0, 0.95 -1.0, 1.25 -1.0, 1.50 1.0, 1.85 1.0, 2.05 -0.35, 2.22 0.15, 2.36 0.0);
    face(p, &mien::CURIOUS, 0.45 * side, -1.0, seeks);
    p.head += vec3(-0.22, 0.16 * side, 0.0) * seeks;
    p.roll -= 0.24 * side * round;
    p.at.x += 0.16 * side * round;
    // And there they are again. It looks down at them; it knew that all the time.
    face(p, &mien::SURPRISED, 0.0, -1.0, hold(t - FLAT - 0.50, 0.50, 0.10, 0.10));
    p.head.x -= 0.16 * hold(t - FLAT - 0.50, 0.50, 0.12, 0.12);
    face(p, &mien::SMUG, 0.0, 0.0, smooth(FLAT + 1.0, FLAT + 1.1, t));
    b.wet *= if t > SHAKES + 0.3 { (-6.0 * b.dt).exp() } else { 1.0 };
    if b.now(SHAKES) {
        c.sound(Sound::Shake, 1.0, 0.8);
        b.washes(c);
    }
    for i in 0..7 {
        if b.now(SHAKES + 0.10 + 0.14 * i as f32) {
            let s = [1.0, -1.0][i % 2];
            for (x, y) in [(0.75, 1.3), (0.85, 0.8), (0.45, 1.75)] {
                c.fx.pop(if i % 3 == 2 { Bit::Crumb(0xF4FBFD) } else { Bit::Sweat }, vec2(s * x, y), c.rng);
            }
        }
    }
    if b.now(SHAKES + 0.45) {
        // Some of it lands on whoever stands there.
        if b.tale.gift.is_none() {
            gives(b, c, 2.4, false);
        }
    }
    if b.now(POOF) {
        c.sound(Sound::Burst, 0.8, 0.6);
        c.sound(Sound::Puff, 0.8, 0.8);
        for x in [-1.0, -0.6, 0.0, 0.6, 1.0] {
            c.fx.pop(Bit::Feather, vec2(x, 1.9 - 0.6 * x.abs()), c.rng);
        }
        b.both.mark(c);
    }
    if b.now(POOF + 1.15) {
        b.both.say(c, "fluff");
    }
    if b.now(FLAT) {
        c.sound(Sound::Sigh, 1.2, 0.35);
    }
    done(b, c, FLAT + 1.20);
}
/// So far from the duck there is still picture enough for a pointer that wears something.
fn close(p: &Vec2) -> bool {
    p.x.abs() < 1.35 && p.y > 0.3 && p.y < 2.3
}
/// There is a pointer to give something to. (Nobody would see it under a finger.)
pub fn takes(b: &Bath) -> bool {
    !b.touch && b.hand.is_some_and(|p| close(&p))
}
/// Some foam lands on the tip of somebody's pointer.
#[optimize(size)]
fn gives(b: &mut Bath, c: &mut Ctx, long: f32, crown: bool) {
    if let Some(at) = b.hand.filter(|_| takes(b)) {
        b.tale.gift = Some(Gift { at, t: 0.0, long, crown });
        c.sound(Sound::Plop, 1.3, 0.4);
    }
}
/// It goes wherever the pointer goes, and slides off in the end; at once when that goes away.
#[optimize(size)]
pub fn wears(b: &mut Bath, dt: f32) {
    let hand = b.hand;
    if let Some(g) = &mut b.tale.gift {
        g.t += dt;
        match hand.filter(close) {
            Some(p) => g.at = p,
            None => g.long = g.long.min(g.t + 0.3),
        }
        if g.t > g.long {
            b.tale.gift = None;
        }
    }
}

/// On the fifth day it is their turn. There are two kings now, and they greet each other.
#[optimize(size)]
pub fn yours(b: &mut Bath, c: &mut Ctx) {
    let t = b.u;
    let p = &mut *c.pose;
    Bath::sits(p, b.t);
    let hand = b.hand.unwrap_or(Vec2::new(0.8 * b.side, 1.2));
    let look = vec2((hand.x * 0.8).clamp(-0.9, 0.9), ((hand.y - 1.1) * 0.8).clamp(-0.8, 0.8));
    let on = smooth(0.0, 0.2, t);
    p.head.y += 0.40 * look.x * on;
    face(p, &mien::KEEN, look.x, look.y, hold(t, 0.95, 0.15, 0.10));
    face(p, &mien::SMUG, look.x, look.y, smooth(0.90, 1.0, t));
    let bows = bump(part(1.05, 1.60, t));
    p.head.x -= 0.34 * bows;
    p.squash *= 1.0 - 0.05 * bows;
    if b.now(0.35) {
        gives(b, c, 5.0, true);
        c.sound(Sound::Puff, 1.3, 0.5);
        c.sound(Sound::Proud, 1.2, 0.35);
    }
}

/// The hill has melted, and it is on the ground again.
const GROUND: f32 = 5.10;
/// There is too much foam in there. It gets higher and higher, and so does whoever sits on it.
#[optimize(size)]
fn towers(b: &mut Bath, c: &mut Ctx) {
    let t = b.u;
    const TOP: f32 = 1.45;
    const LEAKS: f32 = 3.40;
    let k = smooth(0.15, TOP, t) * (1.0 - smooth(LEAKS, GROUND, t));
    b.tale.heap = k;
    b.suds = b.suds.max(smooth(0.0, 0.5, t));
    let high = 0.62 * k;
    let wob = 0.05 * osc(t, 1.1) * k;
    b.cut = lerp(CUT, CUT + 0.30, k);
    let p = &mut *c.pose;
    Bath::sits(p, t);
    p.at.y += high;
    p.hips.x += wob;
    p.roll -= 0.05 * osc(t - 0.1, 1.1) * k;
    wings(p, lerp(0.9, 0.75 + 0.2 * osc(t, 1.1).abs(), k), lerp(0.6, 0.0, k));
    // Up there it feels its way first: then the view is rather good.
    face(p, &mien::SURPRISED.shut(), 0.0, -0.8, hold(t - 0.35, 1.0, 0.12, 0.10));
    p.head.x -= 0.22 * hold(t - 0.40, 0.9, 0.15, 0.15);
    let looks = hold(t - TOP + 0.05, LEAKS - TOP + 0.1, 0.15, 0.15);
    let side = k!(t; 1.5 0.0, 1.85 1.0, 2.30 1.0, 2.70 -1.0, 3.10 -1.0, 3.35 0.0);
    face(p, &mien::SMUG, 0.8 * side, 0.25, looks);
    p.head += vec3(0.16, 0.40 * side, 0.0) * looks;
    // It comes down slowly, and does as if it had wanted that.
    face(p, &mien::SPEECHLESS, 0.0, 0.0, hold(t - LEAKS - 0.05, GROUND - LEAKS + 0.1, 0.12, 0.15));
    for i in 0..5 {
        if b.now(0.20 + 0.24 * i as f32) {
            c.sound(Sound::Puff, 0.9 + 0.12 * i as f32, 0.45);
            c.sound(Sound::SquishOut, 0.8 + 0.1 * i as f32, 0.3);
            c.soft.bounce(0.7);
        }
    }
    if b.now(TOP + 0.45) {
        b.both.say(c, "tower");
    }
    if b.now(LEAKS) {
        c.sound(Sound::Sigh, 0.8, 0.5);
    }
    for i in 0..5 {
        if b.now(LEAKS + 0.25 + 0.30 * i as f32) {
            c.sound(Sound::Pop, 1.5 - 0.1 * i as f32, 0.25);
            let x = [0.7, -0.6, 0.3, -0.3, 0.8][i];
            b.soap(vec2(x, 0.8), vec2(0.2 * x, 0.35), 0.08, 0.8);
        }
    }
    if t > GROUND {
        leaves(b, c, t - GROUND);
        b.wet *= (-3.0 * b.dt).exp();
        if b.now(GROUND + 0.1) && b.on.is_some() {
            b.washes(c);
        }
    }
    done(b, c, GROUND + OUT + 0.45);
}

/// It shakes itself, and all of its foam comes off in one piece. That opens its eyes.
#[optimize(size)]
fn doubles(b: &mut Bath, c: &mut Ctx) {
    let t = b.u;
    const SHAKES: f32 = 0.80;
    const LANDS: f32 = SHAKES + 0.95;
    const EYES: f32 = LANDS + 0.65;
    const NODS: f32 = EYES + 0.75;
    const MELTS: f32 = NODS + 1.05;
    const GONE: f32 = MELTS + 1.0;
    let s = b.side;
    leaves(b, c, t);
    let shakes = hold(t - SHAKES, 0.75, 0.10, 0.12);
    let moves = smooth(SHAKES + 0.5, LANDS, t) * (1.0 - smooth(GONE + 0.2, GONE + 0.6, t));
    // (It makes room for the other one; where there is not much, that one has to stand further out.)
    let own = (c.free(-s) - 1.02).clamp(0.20, 0.62);
    let far = (1.60 - own).min(c.free(s) - 0.60);
    // (And as a puddle it is wider than it was.)
    let far = far - (far + 0.80 - c.free(s)).max(0.0) * smooth(MELTS, GONE - 0.3, t);
    let p = &mut *c.pose;
    p.at.x -= own * s * moves;
    p.yaw += 0.42 * osc(t - SHAKES, 5.0) * shakes + 0.35 * s * hold(t - LANDS, GONE - LANDS, 0.25, 0.3);
    p.head.y -= 0.35 * osc(t - SHAKES - 0.04, 5.0) * shakes;
    mien::TICKLED.shut().on(p, shakes);
    // It looks round. There is somebody. Very slowly it nods back.
    face(p, &mien::SURPRISED.shut(), 0.9 * s, 0.0, hold(t - LANDS - 0.25, NODS - LANDS + 0.1, 0.08, 0.12));
    p.head.y += 0.45 * s * hold(t - LANDS - 0.20, GONE - LANDS, 0.12, 0.25);
    face(p, &mien::SPEECHLESS, 0.9 * s, 0.0, hold(t - NODS - 0.35, MELTS - NODS - 0.2, 0.08, 0.10));
    p.head.x -= 0.26 * bump(part(NODS + 0.45, NODS + 0.95, t));
    face(p, &mien::CURIOUS, 0.9 * s, -0.7, hold(t - MELTS - 0.05, 1.05, 0.10, 0.12));
    p.head.x -= 0.16 * hold(t - MELTS - 0.1, 0.9, 0.15, 0.15);
    // Did you see that, too?
    face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(GONE + 0.08, GONE + 0.18, t));
    b.wet *= if t > SHAKES + 0.3 { (-6.0 * b.dt).exp() } else { 1.0 };
    let flies = part(SHAKES + 0.45, LANDS, t);
    b.tale.other = (t > SHAKES + 0.45 && t < GONE).then(|| Other {
        at: vec3(lerp(0.0, far * s, flies), 0.55 * bump(flies) * (1.0 - flies) + 0.5 * (1.0 - flies) * flies, 0.10),
        squash: 1.0 - 0.22 * hold(t - LANDS, 0.35, 0.03, 0.25) - 0.86 * smooth(MELTS, GONE, t),
        eyes: smooth(EYES, EYES + 0.10, t) * (1.0 - hold(t - EYES - 0.45, 0.14, 0.04, 0.04)),
        nod: bump(part(NODS, NODS + 0.45, t)),
        left: smooth(SHAKES + 0.45, SHAKES + 0.70, t) * (1.0 - smooth(GONE - 0.25, GONE, t)),
        hat: (if b.tale.hat { 1.0 - smooth(GONE - 0.25, GONE, t) } else { 0.0 }, smooth(0.0, 0.9, flies)),
    });
    if b.now(SHAKES + 0.35) {
        b.tale.hat = b.on.is_some_and(|f| f.who == who::HAT && f.grown > 0.5);
    }
    if b.now(SHAKES) {
        c.sound(Sound::Shake, 1.0, 0.8);
    }
    for i in 0..4 {
        if b.now(SHAKES + 0.08 + 0.15 * i as f32) {
            for y in [0.8, 1.4] {
                c.fx.pop(Bit::Sweat, vec2([0.8, -0.8][i % 2], y), c.rng);
            }
        }
    }
    if b.now(SHAKES + 0.45) {
        b.on = None;
        c.sound(Sound::Pop, 0.6, 0.8);
        c.sound(Sound::Puff, 0.9, 0.5);
    }
    if b.now(LANDS) {
        c.sound(Sound::Plop, 0.6, 0.7);
        c.sound(Sound::SquishIn, 0.7, 0.6);
    }
    if b.now(EYES) {
        c.sound(Sound::Tick, 1.4, 0.4);
    }
    if b.now(NODS + 0.1) {
        c.sound(Sound::Muffled, 1.2, 0.35);
    }
    if b.now(MELTS) {
        c.sound(Sound::Sigh, 1.1, 0.4);
        c.sound(Sound::Slide, 1.3, 0.25);
    }
    if b.now(GONE + 0.30) {
        b.both.say(c, "double");
    }
    done(b, c, GONE + 1.70);
}

/// The other one has a shadow, too.
#[optimize(size)]
pub fn behind(b: &Bath, c: &mut Canvas, cam: &Cam) {
    if let Some(o) = &b.tale.other {
        let left = o.left * (1.0 - smooth(0.0, 0.16, b.gone));
        tub::shade(c, cam, o.at, 0.40, 0.6 * left * (1.0 - o.at.y / 0.6).clamp(0.0, 1.0));
    }
}
#[optimize(size)]
pub fn props(b: &Bath, rig: &mut Rig, cam: &Cam) {
    let left = 1.0 - smooth(0.0, 0.16, b.gone);
    if b.tale.heap > 0.0 && left > 0.0 {
        // Under it and around it, on the tub.
        let k = b.tale.heap;
        let balls: Vec<Ball> = (0..11).map(|i| {
            let (a, high, out, r) = if i < 7 { ((i as f32 - 3.0) * 0.42, 0.60, 0.72, 0.27) } else { ((i as f32 - 8.5) * 0.50, 0.92, 0.60, 0.24) };
            let grown = smooth(0.06 * i as f32, 0.06 * i as f32 + 0.35, k);
            Ball { at: vec3(a.sin() * out * 1.02, lerp(0.42, high, grown), a.cos() * out), r: r * left.max(0.01), grown }
        }).collect();
        b.heaps.borrow_mut()[2].draw(rig, &balls, cam);
    }
    if let Some(o) = b.tale.other.filter(|_| left > 0.0) {
        other(b, &o, left, rig, cam);
    }
    if let Some(g) = b.tale.gift.filter(|_| left > 0.0) {
        // (An arrow points up and to the left: a tuft hangs on its middle, and a crown sits on its tip.)
        let off = smooth(g.long - 0.6, g.long, g.t);
        let balls = if g.crown { [(-0.08, -0.02, 0.085), (0.03, -0.04, 0.090), (0.14, -0.02, 0.085), (0.03, 0.09, 0.075), (0.045, 0.19, 0.045)] } else { [(0.02, -0.08, 0.075), (0.11, -0.10, 0.070), (0.20, -0.08, 0.060), (0.08, -0.20, 0.060), (0.14, -0.28, 0.045)] };
        let balls: [Ball; 5] = std::array::from_fn(|i| {
            let ((x, y, r), from) = (balls[i], 0.07 * i as f32);
            // (Where it is seen is where the pointer is: what stands nearer to us is lower in the picture.)
            Ball { at: vec3(g.at.x + x, g.at.y + y - 0.5 * off * off + 0.1, 1.0), r, grown: smooth(from, from + 0.19, g.t) * (1.0 - smooth(0.5, 1.0, off)) * left }
        });
        b.heaps.borrow_mut()[3].draw(rig, &balls, cam);
    }
}
/// The one that has come off it: as white as snow, and not very firm.
#[optimize(size)]
fn other(b: &Bath, o: &Other, left: f32, rig: &mut Rig, cam: &Cam) {
    let place = |x: f32, y: f32, z: f32| o.at + vec3(x / o.squash.max(0.36).sqrt(), y * o.squash, z);
    let bow = 0.10 * o.nod;
    let (hat, own) = (o.hat.0 > 0.0, left * lerp(0.55, 1.0, o.squash.clamp(0.0, 1.0)));
    let curl = if hat { 0.0 } else { 1.0 };
    let mut balls: Vec<Ball> = [
        (0.0, 0.42, 0.0, 0.42), (-0.26, 0.24, 0.10, 0.25), (0.26, 0.24, 0.10, 0.25), (0.0, 0.20, 0.22, 0.24), (0.0, 0.98 - bow, 0.05 + bow, 0.36), (0.0, 0.72, 0.05, 0.36),
        (-0.42, 0.55, 0.05, 0.13), (0.42, 0.55, 0.05, 0.13), (0.0, 0.90 - 1.2 * bow, 0.40 + bow, 0.12), (0.05, 1.36 - 1.3 * bow, 0.02 + bow, 0.09), (0.12, 1.45 - 1.4 * bow, 0.02 + bow, 0.06),
    ].iter().enumerate().map(|(i, (x, y, z, r))| Ball { at: place(*x, *y, *z), r: *r, grown: own * o.left * if i > 8 { curl } else { 1.0 } }).collect();
    if hat {
        // The front half of the crown that has been on the duck's head: it flies along, and gets as small as this head is.
        let k = o.hat.1;
        let ring = [-0.33, -0.233, 0.0, 0.233, 0.33].map(|x: f32| (x, 1.84, 0.08 + (0.109 - x * x).max(0.0).sqrt(), 0.17));
        balls.extend(ring.into_iter().chain([(0.0, 2.08, 0.05, 0.22), (0.05, 2.26, 0.05, 0.15), (0.0, 2.40, 0.05, 0.09)]).map(|(x, y, z, r)| {
            let on = place(0.72 * x, 1.31 + 0.72 * (y - 1.84) - 1.3 * bow, 0.02 + 0.72 * (z - 0.08) + bow);
            Ball { at: (o.at + vec3(x, y, z)).lerp(on, k), r, grown: own * o.hat.0 * lerp(1.0, 0.72, k) }
        }));
    }
    b.heaps.borrow_mut()[2].draw(rig, &balls, cam);
    if o.eyes > 0.05 && o.squash > 0.5 {
        thread_local!(static EYE: crate::mesh::Mesh = {
            let mut m = crate::mesh::Mesh::default();
            for k in 0..17 {
                let a = Vec2::from_angle((k as f32 - 1.0) / 16.0 * TAU) * if k == 0 { 0.0 } else { 1.0 };
                m.pos.push(vec3(a.x, a.y, 0.0));
                m.nrm.push(Vec3::Z);
                m.col.push(crate::raster::hex(0x3A2A24));
            }
            for k in 0..16u32 {
                m.idx.extend([0, 1 + k, 1 + (k + 1) % 16]);
            }
            m
        });
        for x in [-0.15, 0.15] {
            let at = place(x, 1.02 - 1.25 * bow, 0.42 + bow);
            EYE.with(|m| rig.add(m, &(Affine3A::from_translation(at) * Affine3A::from_scale(vec3(0.045, 0.060 * o.eyes, 1.0))), crate::rig::Paint::GENTLE, cam));
        }
    }
}
