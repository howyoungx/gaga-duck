//! What belongs to the bath and is not the bath: what it does with the tub instead of getting into it, how it feels and what it wears for a
//! while afterwards, what it says the next day, and where it goes in that tub when it thinks that nobody looks.
use super::super::mark::{Mark, Near};
use super::super::tale;
use super::*;
use crate::reads;
use crate::rig::Hook;
use crate::synth::Cue;

/// Its own ways to let people wait.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Nobody is at home: this is a tub.
    Lid,
    /// It gets into it, but not into the water.
    Hangs,
    /// A lick will do.
    Washed,
}

/// So long nobody is at home.
const LID: f32 = 2.68;

thread_local! {
    /// Where the tub was when it last let people wait with that, and when: the bath goes on with the same one.
    static LEFT: Cell<Option<(f64, Way, Vat, Option<Lid>)>> = const { Cell::new(None) };
}
/// It has just let them wait with the tub: how, where that is now, and how it sits on its head if it does. From here on somebody else draws
/// it.
pub fn left(c: &Ctx) -> Option<(Way, Vat, Option<Lid>)> {
    LEFT.take().filter(|l| (0.0..1.5).contains(&(c.now.unix - l.0))).map(|l| (l.1, l.2, l.3))
}

/// The tub on its head: how far it is open in front, on the edge that it has behind, and how far it has been lifted off (0 to 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Lid {
    pub gap: f32,
    pub off: f32,
}
impl Lid {
    /// Where the tub is then.
    #[optimize(size)]
    pub fn vat(&self) -> Vat {
        // The brim is so high above the ground: below its beak. And so far it opens (radians).
        const BRIM: f32 = 0.63;
        const OPENS: f32 = 0.30;
        let up = OPENS * self.gap;
        let hinge = vec3(0.0, TUB.high * (up.cos() - 1.0) + TUB.mouth * up.sin(), TUB.mouth * (up.cos() - 1.0) - TUB.high * up.sin());
        // Off its head it goes so high that all of that has room in it: from there on all of the duck is drawn.
        Vat { at: vec3(0.0, BRIM + TUB.high + 0.86 * self.off, 0.02 + 0.10 * self.off) + hinge, tip: PI - up, ..Vat::HERE }
    }
    /// How far up in there the duck is drawn (measured from the foot of the tub; the brim is at `TUB.high`).
    pub fn under(&self) -> f32 {
        lerp(TUB.high - 0.05, 0.09, smooth(0.0, 0.08, self.gap).max(smooth(0.0, 0.1, self.off)))
    }
    /// In there it is flatter than it is outside: so much of its height is left.
    pub fn flat(&self) -> f32 {
        1.0 - 0.21 * (1.0 - 0.8 * self.off)
    }
}
/// Somebody has knocked at the tub while it has that on its head. It ducks in there; then that opens a little, and it looks out who that is;
/// and then it takes it off. False: it is off by now, or it never was on, and the bath begins.
#[optimize(size)]
pub fn answers(b: &mut Bath, c: &mut Ctx) -> bool {
    let (Some(was), Some(from)) = (b.tale.lid, b.tale.from) else { return false };
    // (Whoever comes when it is taking it off already has not knocked.)
    const LOOKS: f32 = 0.36;
    let t = b.u;
    let waits = if was.off < 0.05 { LOOKS } else { 0.0 };
    let long = waits + 0.26 * (1.0 - was.off);
    if t >= long {
        (b.tale.lid, b.tale.under, b.tale.from, b.u) = (None, None, Some(Lid { gap: 0.0, off: 1.0 }.vat()), t - long);
        b.old = Some((b.pose, 0.14));
        return false;
    }
    let off = lerp(was.off, 1.0, smooth(waits, long, t));
    let opens = if waits > 0.0 { back_out(part(0.08, 0.20, t)) } else { 0.0 };
    let lid = Lid { gap: was.gap.max(opens) * (1.0 - smooth(0.0, 0.7, off)), off };
    // It goes on from where it is just now: it may tremble, or be on its way down onto its head.
    let mut vat = lid.vat();
    // (Open it shakes less: its brim lies close to both cheeks then.)
    let (left, jolt) = (1.0 - smooth(0.0, 0.10, t), if waits > 0.0 { hold(t, 0.14, 0.015, 0.10) * (1.0 - 0.7 * was.gap) } else { 0.0 });
    vat.at += (from.at - was.vat().at) * left - Vec3::Y * 0.05 * jolt;
    vat.lean = from.lean * left + 0.07 * osc(t, 9.0) * jolt;
    (b.vat, b.tale.under) = (vat, Some(lid.under()));
    let you = c.hand.pointer.map_or(0.0, |p| ((p.x - c.spot.x) / c.unit).clamp(-1.0, 1.0));
    let p = &mut *c.pose;
    p.squash *= lid.flat() - 0.07 * jolt;
    face(p, &mien::SURPRISED.shut(), 0.9 * you, 0.1, 1.0 - smooth(0.1, 0.4, off));
    mien::RESIGNED.on(p, smooth(0.1, 0.5, off));
    wings(p, 0.35 + 1.0 * smooth(0.0, 0.5, off), 0.2);
    for (at, sound, pitch, gain) in [(1e-4, Sound::Bonk, 1.0, 0.7), (0.08, Sound::Squeak, 0.7, 0.35)] {
        if waits > 0.0 && b.now(at) {
            c.sound(sound, pitch, gain);
        }
    }
    if b.now(waits + 1e-4) {
        c.sound(Sound::Ga, 0.9, 0.4);
    }
    true
}
/// It is to do something else, `t` seconds ago by now, and this was the last step of that: like a cork the tub goes up off its head, and it
/// is gone before it comes down again. (It has to be off before it is small, or the head would come out through it.)
#[optimize(size)]
pub fn pops(vat: &mut Vat, under: &mut f32, t: f32, dt: f32) {
    vat.at.y += 1.05 * (smooth(0.0, 0.17, t) - smooth(0.0, 0.17, t - dt));
    vat.size = vat.size.min(1.0 - smooth(0.10, 0.26, t));
    *under = lerp(*under, 0.09, smooth(0.0, 0.05, t));
}

pub struct Balks {
    way: Way,
    tub: Tub,
    vat: Vat,
    full: f32,
    cut: f32,
    /// With the tub on its head: how that sits there, and how far up in there the duck is drawn.
    lid: Option<Lid>,
    under: Option<f32>,
    /// A grain of corn that it has had in its tuft all day: where, how large.
    corn: Option<(Vec3, f32)>,
    gone: Option<f32>,
}
pub fn balk(way: Way) -> Box<dyn Act> {
    LEFT.set(None);
    Box::new(Balks { way, tub: Tub::new(TUB), vat: Vat { size: 0.0, ..Vat::HERE }, full: 0.0, cut: f32::MIN, lid: None, under: None, corn: None, gone: None })
}

/// The duck has this tub over its head. Nothing is drawn of it that is further up in there than `under` (measured from the foot of the
/// tub), and nothing that would come out through the staves: its beak and its head are wider than the tub.
pub fn roofed(rig: &mut Rig, vat: &Vat, under: f32, cam: &Cam) {
    let own = vat.place().inverse();
    rig.only(cam, &|p| {
        let q = own.transform_point3(p);
        let wide = lerp(TUB.foot, TUB.mouth, (q.y / TUB.high).clamp(0.0, 1.0)) - THICK;
        q.y - if q.x.hypot(q.z) > wide - 0.03 { TUB.high - 0.03 } else { under }
    });
}

impl Balks {
    /// One of its lines for that.
    fn says(c: &mut Ctx, occasion: &str) {
        if let Some(k) = super::super::find("bath") {
            super::super::says(c, k, occasion, 0);
        }
    }
    #[optimize(size)]
    fn lid(&mut self, c: &mut Ctx) {
        let t = c.t;
        const ON: f32 = 0.42;
        const PEEPS: f32 = 1.10;
        const SHUTS: f32 = 2.02;
        const OFF: f32 = 2.24;
        let flies = part(0.05, ON, t);
        let gap = back_out(part(PEEPS, PEEPS + 0.18, t)) * (1.0 - smooth(SHUTS - 0.05, SHUTS, t));
        let off = smooth(OFF, LID - 0.03, t);
        let p = &mut *c.pose;
        // Out from behind it, over, and down over its head: a belly and two feet are all that is left of it.
        let lid = Lid { gap, off };
        p.squash *= 1.0 - (1.0 - lid.flat()) * smooth(ON - 0.06, ON + 0.02, t) - 0.06 * hold(t - ON, 0.22, 0.03, 0.15) - 0.04 * hold(t - SHUTS, 0.18, 0.03, 0.12);
        let from = vec3(0.0, 0.60, -1.15);
        let k = flies * flies * (3.0 - 2.0 * flies);
        self.vat = lid.vat();
        if t < ON {
            self.vat = Vat { at: from.lerp(self.vat.at, k) + Vec3::Y * 1.75 * bump(flies), tip: PI * smooth(0.05, 0.62, flies), size: lerp(0.35, 1.0, smooth(0.0, 0.6, flies)), ..Vat::HERE };
        } else {
            let low = 0.03 * hold(t - ON, 0.16, 0.02, 0.12) + 0.03 * hold(t - SHUTS, 0.16, 0.02, 0.12);
            self.vat.at.y += 0.010 * osc(t, 1.3) - low;
            self.vat.lean = 0.02 * osc(t, 1.3) + 0.05 * osc(t - SHUTS, 7.0) * hold(t - SHUTS, 0.2, 0.02, 0.15);
        }
        self.lid = (flies > 0.72).then_some(lid);
        self.under = self.lid.map(|l| l.under());
        face(p, &mien::SMUG, 0.0, 0.3, smooth(0.0, 0.10, t) * (1.0 - smooth(ON, ON + 0.05, t)));
        // Two eyes: to the left, to the right. There they are!
        let look = k!(t; 1.24 -0.9, 1.44 -0.9, 1.56 0.9, 1.74 0.9, 1.82 0.0);
        face(p, &mien::SQUINT, look, 0.1, smooth(ON, ON + 0.1, t));
        p.face.cross = 0.0;
        face(p, &mien::SURPRISED.shut(), 0.0, 0.1, smooth(1.80, 1.85, t) * (1.0 - smooth(OFF, OFF + 0.1, t)));
        mien::RESIGNED.on(p, smooth(OFF + 0.05, OFF + 0.15, t));
        wings(p, 0.35 * flies + 1.0 * smooth(OFF - 0.05, OFF + 0.2, t), 0.2);
        for (at, s, pitch, gain) in [(0.05, Sound::Whoosh, 1.2, 0.4), (ON, Sound::Bonk, 0.8, 0.7), (PEEPS, Sound::Squeak, 0.7, 0.35), (SHUTS, Sound::Bonk, 0.95, 0.7), (OFF, Sound::Ga, 0.9, 0.4)] {
            if c.at(at) {
                c.sound(s, pitch, gain);
            }
        }
        if c.at(ON) {
            c.soft.bounce(-1.5);
        }
        if c.at(ON + 0.18) {
            Self::says(c, "lid");
        }
    }
    #[optimize(size)]
    fn hangs(&mut self, c: &mut Ctx) {
        let t = c.t;
        const UP: f32 = 0.52;
        const SLIPS: f32 = 1.82;
        const FALLS: f32 = 2.16;
        // The tub gets under it, and it gets no further than onto the brim.
        let k = part(0.12, UP, t);
        self.vat = Vat { at: vec3(0.0, 0.0, -1.5 * (1.0 - smooth(0.0, 0.75, k))), size: smooth(0.0, 0.7, k), ..Vat::HERE };
        self.full = WATER;
        let slips = smooth(SLIPS, SLIPS + 0.10, t);
        let falls = part(FALLS, FALLS + 0.18, t);
        let p = &mut *c.pose;
        let stands = smooth(0.7, 1.0, k);
        p.at.y = lerp(4.0 * 0.90 * k * (1.0 - k), 0.0, stands) + 0.52 * smooth(0.45, 1.0, k) * (1.0 - falls * falls);
        p.squash *= 1.0 - 0.14 * hold(t, 0.18, 0.08, 0.06) + 0.12 * stands * (1.0 - falls);
        // Its feet are as far apart as they get, and all of it trembles.
        let shakes = osc(t, 9.0) * hold(t - UP, FALLS - UP, 0.10, 0.05);
        // (Both stand on the brim, until one of them slips off that: the other one stays where it is while all of it tips over.)
        for (((f, on), m), [s, tips]) in p.foot.iter_mut().zip(&mut p.planted).zip([1.0, -1.0]).zip([[slips, 0.0], [0.0, slips]]) {
            *on = (1.0 - s) * stands * (1.0 - falls);
            f.at += vec3(m * (0.46 - 0.34 * s), 0.02 - 0.30 * s - 0.12 * tips, 0.05) * stands * (1.0 - falls);
            f.yaw += 0.7 * stands * (1.0 - falls);
        }
        p.hips.x += 0.010 * shakes;
        p.roll += (0.012 * osc(t, 4.5) - 0.17 * slips) * stands * (1.0 - falls);
        let flails = hold(t - SLIPS, FALLS + 0.15 - SLIPS, 0.04, 0.05);
        wings(p, 1.05 * stands + 0.4 * osc(t, 6.0) * flails, -0.15);
        // The water is very far down. It looks at that, and at them.
        face(p, &mien::STARTLED.shut(), 0.0, -1.0, hold(t - UP + 0.10, 0.62, 0.08, 0.06));
        p.head.x -= 0.26 * hold(t - UP + 0.10, 0.62, 0.10, 0.10);
        face(p, &mien::SMUG, 0.0, 0.05, hold(t - 1.02, SLIPS - 1.02, 0.08, 0.04));
        face(p, &mien::STARTLED, 0.4, -0.9, smooth(SLIPS, SLIPS + 0.05, t));
        self.cut = if falls > 0.3 { CUT } else { f32::MIN };
        for (at, s, pitch, gain) in [(0.12, Sound::Whoosh, 1.1, 0.4), (UP, Sound::Thud, 1.2, 0.45), (SLIPS, Sound::Squeak, 1.2, 0.6), (FALLS - 0.02, Sound::Surprise, 1.1, 0.5)] {
            if c.at(at) {
                c.sound(s, pitch, gain);
            }
        }
        if c.at(UP + 0.20) {
            Self::says(c, "hangs");
        }
    }
    #[optimize(size)]
    fn washed(&mut self, c: &mut Ctx) {
        let t = c.t;
        let s = 1.0;
        const TURNS: f32 = 1.12;
        const CORN: f32 = 1.40;
        const BACK: f32 = 1.92;
        let p = &mut *c.pose;
        // One lick; once over the face; and that was that.
        let licks = hold(t, 0.52, 0.16, 0.08);
        let wipes = hold(t - 0.46, 0.50, 0.08, 0.10);
        p.wing[0].raise += 1.25 * licks + 1.35 * wipes;
        p.wing[0].swing += 1.25 * licks + 1.0 * wipes;
        p.head += vec3(-0.10, 0.42, -0.12) * licks + vec3(0.0, 0.30 + 0.12 * osc(t, 4.0), -0.20 + 0.10 * osc(t, 4.0)) * wipes;
        face(p, &mien::KEEN, 0.8, -0.3, licks);
        p.face.tongue = p.face.tongue.max(licks);
        p.beak = p.beak.max(0.35 * licks);
        mien::BLISS.on(p, wipes);
        face(p, &mien::SMUG, 0.0, 0.05, hold(t - 0.94, 0.28, 0.06, 0.08));
        p.squash *= 1.0 + 0.04 * hold(t - 0.94, 0.28, 0.08, 0.1);
        // It goes. Something has fallen out of its tuft.
        let goes = smooth(TURNS, TURNS + 0.22, t) * (1.0 - smooth(BACK, BACK + 0.24, t));
        p.yaw += 0.85 * s * goes;
        p.at.x += 0.20 * s * smooth(TURNS, CORN, t) * (1.0 - smooth(BACK, BACK + 0.24, t));
        for (i, at) in [TURNS + 0.02, TURNS + 0.20].into_iter().enumerate() {
            let k = bump(part(at, at + 0.18, t));
            p.foot[i].at.y += 0.07 * k;
            p.at.y += 0.02 * k;
        }
        let sees = hold(t - CORN - 0.16, 0.34, 0.06, 0.06);
        face(p, &mien::SURPRISED.shut(), -0.5, -1.0, sees);
        p.head += vec3(-0.22, -0.25, 0.0) * sees;
        face(p, &mien::SPEECHLESS, -0.6, 0.0, smooth(CORN + 0.46, CORN + 0.54, t));
        let falls = t - CORN + 0.20;
        let left = 1.0 - smooth(2.55, 2.72, t);
        self.corn = (falls > 0.0 && left > 0.0).then(|| {
            // Down past its cheek, and once up from the ground.
            let y = if falls < 0.36 { 1.98 - 14.5 * falls * falls } else { 0.10 + 0.22 * bump(part(0.36, 0.60, falls)) };
            (vec3(-0.10 - 0.62 * part(0.0, 0.36, falls) - 0.14 * part(0.36, 0.6, falls), y.max(0.10), 0.55), left)
        });
        for (at, s, pitch, gain) in [(0.20, Sound::Nibble, 1.2, 0.35), (0.52, Sound::Rustle, 1.1, 0.35), (CORN + 0.16, Sound::Tick, 1.3, 0.6), (CORN + 0.40, Sound::Tick, 1.6, 0.3)] {
            if c.at(at) {
                c.sound(s, pitch, gain);
            }
        }
        for at in [TURNS + 0.18, TURNS + 0.36] {
            if c.at(at) {
                c.sound(Sound::Step, 1.0, 0.3);
            }
        }
        if c.at(CORN + 0.50) {
            Self::says(c, "washed");
        }
    }
}

impl Act for Balks {
    fn name(&self) -> &'static str {
        "bath.balk"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let over = match self.way {
            Way::Lid => {
                self.lid(c);
                LID
            }
            Way::Hangs => {
                self.hangs(c);
                2.36
            }
            Way::Washed => {
                self.washed(c);
                2.75
            }
        };
        if self.way != Way::Washed && self.vat.size > 0.3 {
            LEFT.set(Some((c.now.unix, self.way, self.vat, self.lid)));
        }
        if c.t > over { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        // (The bath has taken it over.)
        if self.way != Way::Washed && LEFT.get().is_none() {
            return false;
        }
        let t = self.gone.get_or_insert(0.0);
        *t += dt;
        self.full = 0.0;
        if let Some(under) = &mut self.under {
            pops(&mut self.vat, under, *t, dt);
            return self.vat.size > 0.0;
        }
        self.vat.size = self.vat.size.min(1.0 - smooth(0.0, 0.18, *t));
        *t < 0.2
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        // (With the tub on its head there is a belly right below the brim: whoever takes hold there has the duck.)
        let v = self.vat;
        let up = if v.tip > 1.0 { 0.0 } else { 0.28 };
        v.size > 0.6 && ((at - vec2(v.at.x, v.at.y - 0.1 * v.at.z + up)) / vec2(0.98, 0.34)).length() < 1.0
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        self.wants(at, of)
    }
    fn room(&self) -> Room {
        Room { left: 1.75, right: 1.75, up: 3.05, down: 0.50 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        if self.vat.tip > 1.0 { self.vat.at.y + 0.12 } else { 0.20 + 1.85 * p.squash + p.at.y }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.vat.size > 0.02 && self.vat.tip == 0.0 {
            tub::shade(c, cam, self.vat.at, TUB.foot * self.vat.size, self.vat.size);
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.gone.is_some() && self.way != Way::Washed && LEFT.get().is_none() {
            return;
        }
        if self.cut > f32::MIN {
            above(rig, self.cut, Some(self.vat.at), cam);
        }
        // (It has that on, and takes it along until it is off.)
        let cam = &if self.under.is_some() { cam.worn() } else { *cam };
        if let Some(under) = self.under {
            roofed(rig, &self.vat, under, cam);
        }
        if self.vat.size > 0.02 {
            let place = self.vat.place();
            self.tub.draw(rig, &place, self.full > 0.0, cam);
            if self.full > 0.0 {
                tub::water(rig, &place, &TUB, self.full, cam);
            }
        }
        if let Some((at, left)) = self.corn {
            let size = Affine3A::from_scale(Vec3::splat(left * (1.0 - smooth(0.0, 0.18, self.gone.unwrap_or(0.0)))));
            toys::kernel(rig, &(Affine3A::from_translation(at) * Affine3A::from_rotation_z(at.y * 5.0) * size), cam);
        }
    }
}

/// People have their pointer on it in the menu. A bath! Its tuft lies flat already, and it gets smaller, on the far side.
#[optimize(size)]
pub fn seen(p: &mut Pose, t: f32, k: f32, you: f32) {
    reads::shrinks(p, t, k, you);
    let down = smooth(0.0, 0.7, t) * k;
    p.tuft += LIMP * 0.45 * down;
    p.hips.x -= 0.10 * you * down;
    p.roll += 0.03 * you * down;
}

/// For twenty minutes it is as fluffy as a new towel, and one bubble has stayed on the tip of its tuft.
#[derive(Default)]
pub struct Fresh {
    t: f32,
    /// When that has been burst.
    burst: Option<f32>,
    heap: RefCell<Heap>,
    at: Cell<Vec2>,
}
/// After so many seconds there is another one. Nobody knows where they come from.
const ANOTHER: f32 = 40.0;
impl Fresh {
    fn round(&self) -> f32 {
        let t = self.t - self.burst.map_or(0.0, |b| b + ANOTHER);
        if t < 0.0 { 0.0 } else { back_out(part(0.0, 0.35, t)) }
    }
}
impl Mark for Fresh {
    #[optimize(size)]
    fn step(&mut self, n: &mut Near) -> bool {
        self.t += n.dt;
        if n.pressed && self.round() > 0.5 {
            self.burst = Some(self.t);
            n.cues.push(Cue::new(Sound::Pop, 1.7, 0.6));
            n.soft.kick(Node::Tuft, vec3(2.0, -2.5, 0.0));
            for x in [-0.08, 0.0, 0.08] {
                n.fx.pop(Bit::Drop, self.at.get() + vec2(x, 0.0), n.rng);
            }
        }
        true
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let tip = rig.hook(Hook::Tuft).transform_point3(vec3(0.03, 0.10, 0.0));
        let q = cam.at(tip);
        self.at.set(cam.stage(q));
        if self.round() * on > 0.02 {
            let grown = self.round() * on * (0.95 + 0.05 * osc(self.t, 0.5));
            self.heap.borrow_mut().draw(rig, &[Ball { at: tip, r: 0.079, grown }], cam);
        }
    }
    fn wear(&self, p: &mut Pose, on: f32) {
        p.cheek = p.cheek.map(|x| x + 0.30 * on);
        p.belly += 0.25 * on;
        // Somebody has burst it. It squints up there, and then at them. And when there is another one it knows something that they do not.
        // (Asleep it does not notice.)
        let Some(t) = self.burst.map(|b| self.t - b).filter(|_| p.face.eye.iter().all(|e| e.upper > 0.3)) else { return };
        let (looks, new) = (hold(t, 0.75, 0.05, 0.10) * on, hold(t - ANOTHER - 0.15, 1.5, 0.15, 0.25) * on);
        face(p, &mien::SQUINT, 0.0, 1.0, looks);
        p.head.x += 0.10 * looks;
        p.squash *= 1.0 - 0.05 * hold(t, 0.22, 0.03, 0.16) * on;
        face(p, &mien::SPEECHLESS, 0.0, 0.0, hold(t - 0.75, 0.80, 0.08, 0.20) * on);
        face(p, &mien::SMUG, 0.0, 0.05, new);
        p.head.z += 0.07 * new;
    }
    fn firm(&self) -> f32 {
        -1.0
    }
    fn over(&self, at: Vec2) -> bool {
        self.round() > 0.5 && at.distance(self.at.get()) < 0.20
    }
}

/// The next day. Does it smell of anything? There is still one bubble left in it.
#[derive(Default)]
pub struct Next {
    soap: Option<Soap>,
}
impl Act for Next {
    fn name(&self) -> &'static str {
        "tale"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        const OUT: f32 = 1.08;
        let p = &mut *c.pose;
        p.curious = 0.0;
        let sniffs = hold(t, 0.78, 0.18, 0.12);
        p.head += vec3(-0.20, 0.42, -0.10) * sniffs;
        mien::BLISS.shut().on(p, sniffs);
        p.breath = p.breath.max(sniffs * (0.5 + 0.5 * osc(t, 3.2)));
        // Something wants out.
        let swells = hold(t - 0.74, OUT - 0.70, 0.10, 0.04);
        p.cheek = p.cheek.map(|x| x + 0.8 * swells);
        p.squash *= 1.0 - 0.06 * swells + 0.05 * hold(t - OUT, 0.25, 0.04, 0.18);
        face(p, &mien::SURPRISED, 0.0, 0.0, hold(t - OUT, 0.30, 0.04, 0.10));
        // It is cross-eyed as long as that is close, and looks after it when it goes.
        let goes = smooth(1.75, 2.5, t);
        mien::SQUINT.on(p, hold(t - 1.28, 0.75, 0.08, 0.20));
        face(p, &mien::CURIOUS, 0.7 * goes, 0.2 + 0.8 * goes, smooth(1.85, 2.05, t) * (1.0 - smooth(3.05, 3.20, t)));
        p.head += vec3(0.22, 0.22, 0.0) * goes * (1.0 - smooth(3.05, 3.25, t));
        if c.at(OUT) {
            self.soap = Some(Soap { at: vec2(0.02, 1.02), v: vec2(0.05, 0.10), r: 0.13, t: 0.0, long: 2.05 });
        }
        if c.at(1.95) {
            tale::tell(c, "bath");
        }
        if let Some(s) = &mut self.soap {
            s.t += c.dt;
            s.v += vec2(0.30, 0.42) * c.dt * smooth(0.5, 0.9, s.t);
            s.at += s.v * c.dt;
        }
        if t > 3.45 { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        let Some(s) = &mut self.soap else { return false };
        s.t += dt.max(1e-3);
        s.long = s.long.min(s.t - dt);
        s.t - s.long < 0.3
    }
    #[optimize(size)]
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let Some(s) = &self.soap else { return };
        let mid = cam.at(vec3(s.at.x, s.at.y, 0.95));
        if s.t < s.long {
            let r = s.r * back_out(part(0.0, 0.25, s.t)) * cam.unit;
            if r > 1.0 {
                toys::soap(c, mid, Vec2::splat(r), s.t, None);
            }
        } else {
            toys::burst(c, mid, s.r * cam.unit, cam.unit, s.t - s.long);
        }
    }
}

/// It sits in the tub, in which there is no water, and rows. Nobody has seen that. If somebody does, it sits on a chair.
pub struct Rows {
    tub: Tub,
    vat: Vat,
    t: f32,
    /// When somebody has come near; where the pointer was before.
    seen: Option<f32>,
    was: Option<Vec2>,
    cut: f32,
    pose: Pose,
    gone: f32,
}
impl Default for Rows {
    fn default() -> Self {
        Rows { tub: Tub::new(TUB), vat: Vat { size: 0.0, ..Vat::HERE }, t: 0.0, seen: None, was: None, cut: f32::MIN, pose: Pose::default(), gone: 0.0 }
    }
}
/// It rows for so long; it needs so long to get in, and out again; and this close (pixels at 100%) is close.
const LONG: f32 = 17.0;
const IN: f32 = 0.85;
const COMES: f32 = 160.0;
impl Rows {
    #[optimize(size)]
    fn found(&mut self, c: &Ctx) -> bool {
        let at = c.hand.pointer;
        let moved = match (at, self.was) {
            (Some(a), Some(b)) => a.distance(b) > 1.5,
            (Some(_), None) => self.t > 0.1,
            _ => false,
        };
        self.was = at;
        let near = |p: Vec2| {
            let d = (p - c.spot + Vec2::new(0.0, 0.95 * c.unit)).abs() - Vec2::new(0.70, 0.95) * c.unit;
            d.max(Vec2::ZERO).length() < COMES * c.area.scale
        };
        moved && at.is_some_and(near)
    }
}
impl Act for Rows {
    fn name(&self) -> &'static str {
        "bath.alone"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        let t = self.t;
        if self.found(c) && self.seen.is_none() && t > 0.35 {
            self.seen = Some(t);
        }
        let ends = self.seen.map_or(LONG, |s| (s + 2.6).max(IN + 0.4));
        let out = t - ends;
        let p = &mut *c.pose;
        // The tub gets under it from behind while it is in the air; and away again.
        let (i, o) = (part(0.15, IN, t), part(0.12, 0.62, out));
        self.vat = if out < 0.0 { Vat { at: vec3(0.0, 0.0, -1.5 * (1.0 - smooth(0.05, 0.62, i))), size: smooth(0.0, 0.5, i), ..Vat::HERE } } else { Vat::goes(part(0.2, 1.4, o)) };
        p.at.y += 4.0 * 0.95 * (i * (1.0 - i) + o * (1.0 - o));
        p.squash *= 1.0 - 0.13 * hold(t, 0.20, 0.10, 0.06) - 0.12 * hold(t - IN, 0.25, 0.03, 0.18) - 0.12 * hold(out - 0.62, 0.25, 0.03, 0.18);
        let sits = smooth(IN - 0.1, IN + 0.1, t) * (1.0 - smooth(0.0, 0.15, out));
        p.squash *= 1.0 - 0.05 * sits;
        self.cut = if i > 0.6 && p.at.y < CUT && o < 0.4 { CUT.min(if o > 0.0 { CUT * (1.0 - o) } else { CUT }) } else { f32::MIN };
        let caught = self.seen.map_or(0.0, |s| smooth(s, s + 0.12, t));
        // Heave! And heave! It leans into it, and its boat rocks.
        let rows = sits * smooth(IN + 0.2, IN + 0.8, t) * (1.0 - caught) * (1.0 - hold(t - 9.0, 2.2, 0.3, 0.3));
        let beat = osc(t, 0.62);
        for w in &mut p.wing {
            (w.raise, w.swing) = (lerp(w.raise, 0.95 + 0.28 * osc(t + 0.4, 0.62) * rows, sits), lerp(w.swing, 0.5 + 0.95 * beat, rows));
        }
        p.lean.x -= 0.13 * beat * rows;
        p.head.x += 0.06 * beat * rows;
        let rocks = 0.055 * osc(t, 0.31) * rows;
        p.roll += rocks;
        self.vat.lean = rocks * sits;
        p.at.x += 0.10 * osc(t, 0.155) * sits * (1.0 - caught);
        self.vat.at.x = p.at.x;
        face(p, &mien::KEEN, 0.1, 0.1, rows * smooth(-0.2, 0.4, beat));
        face(p, &mien::SMILE, 0.0, 0.2, rows * (1.0 - smooth(-0.2, 0.4, beat)));
        // Is that land over there? A wing over its eyes, left and right.
        let looks = hold(t - 9.0, 2.2, 0.3, 0.3) * (1.0 - caught) * sits;
        let side = osc(t - 9.0, 0.45);
        face(p, &mien::CURIOUS, side, 0.25, looks);
        p.head.y += 0.50 * side * looks;
        p.wing[0].raise = lerp(p.wing[0].raise, 2.05, looks);
        p.wing[0].swing = lerp(p.wing[0].swing, 0.7, looks);
        // Caught. This is a chair. It always sits here.
        face(p, &mien::STARTLED.shut(), 0.0, 0.0, self.seen.map_or(0.0, |s| hold(t - s, 0.45, 0.04, 0.08)));
        let stiff = self.seen.map_or(0.0, |s| hold(t - s - 0.40, 2.2, 0.10, 0.10));
        face(p, &mien::SMUG, 0.5, 0.9, stiff);
        p.head.x += 0.12 * stiff;
        p.squash *= 1.0 + 0.05 * stiff;
        p.curious *= 1.0 - sits;
        self.pose = *p;
        if out > 1.0 { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.vat.size = self.vat.size.min(1.0 - smooth(0.0, 0.18, self.gone));
        self.cut = self.cut.max(0.0) * (1.0 - smooth(0.0, 0.12, self.gone));
        self.vat.size > 0.0 && self.gone < 0.25
    }
    fn hides(&self, at: Vec2, _of: Option<Region>) -> bool {
        self.vat.size > 0.6 && at.y > -0.1 && at.y < 0.46 && at.x.abs() < 0.9
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.vat.size > 0.02 {
            tub::shade(c, cam, self.vat.at, TUB.foot * self.vat.size, self.vat.size);
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.cut > f32::MIN {
            rig.above(self.cut, cam);
        }
        if self.vat.size > 0.02 {
            self.tub.draw(rig, &self.vat.place(), self.cut > f32::MIN, cam);
        }
    }
}
