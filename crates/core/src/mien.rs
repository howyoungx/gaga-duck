//! Whole faces. A mien is everything a face does at once: eyes, lids, brows, blush, where it looks, the beak with its
//! corners and its tongue, and what fills the cheeks.
//!
//! For acts. `use crate::mien;` and then, in `step`:
//!
//!   mien::LOVE.put(c.pose);                          that face, all of it
//!   mien::SAD.on(c.pose, 0.6);                       sixty per cent of the way from what the pose shows by now
//!   mien::HAPPY.strong(0.5).put(c.pose);             only half as happy; 1.3 overdoes it
//!   mien::CURIOUS.looking(-1.0, 0.4).put(c.pose);    looks to the left of the picture and a little up
//!   mien::WINK.flip().put(c.pose);                   mirrored: the other eye
//!   mien::yawn(t).put(c.pose);                       faces that live: `yawn` runs from 0 to 1, so do `pulled` and `drowsy`;
//!                                                    `chewing`, `laughing`, `dizzy`, `sobbing` go on by the second
//!
//! Put the mien down first, then change single things (`c.pose.beak = ...`). From one act to the next, and from one mien
//! to the next, everything glides: no need to fade by hand. An eye never turns into a sign (hearts, spirals, > <) from
//! one picture to the next, it blinks in between; see `Eye::mix` and life.rs.
//! The body belongs to the act: a sad duck hangs its head as well.
use crate::face::{Eye, Face, Style};
use crate::pose::Pose;
use crate::util::{lerp, smooth};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mien {
    pub face: Face,
    /// 0 shut, 1 wide open.
    pub beak: f32,
    /// How full its cheeks are, of air or of food (see `Pose::cheek`).
    pub cheek: [f32; 2],
}

impl Mien {
    /// The pose shows this face and nothing of the one before.
    #[inline(never)]
    pub fn put(&self, p: &mut Pose) {
        (p.face, p.beak, p.cheek) = (self.face, self.beak, self.cheek);
    }
    /// The pose goes over to this face by `k`, 0 to 1.
    #[inline(never)]
    pub fn on(&self, p: &mut Pose, k: f32) {
        Mien { face: p.face, beak: p.beak, cheek: p.cheek }.mix(self, k.clamp(0.0, 1.0)).put(p);
    }
    /// A touch of this feeling under whatever the face shows by now: `k` times what sets this mien apart from the calm one.
    /// Eyes that are shut, or signs, stay as they are.
    pub fn under(&self, p: &mut Pose, k: f32) {
        let (m, f) = (&self.face, &mut p.face);
        // Eyes that laugh, or are signs, say enough: no faint brows over them.
        let plain = f.eye.iter().map(|e| if e.style == Style::Plain { smooth(-0.1, 0.5, e.lower) } else { 0.0 }).fold(1.0, f32::min);
        for (e, to) in f.eye.iter_mut().zip(m.eye) {
            if e.style == Style::Plain && e.upper > 0.3 && e.lower > 0.3 {
                (e.upper, e.lower) = (e.upper * lerp(1.0, to.upper, k), e.lower * lerp(1.0, to.lower, k));
                (e.size, e.tilt) = (e.size * lerp(1.0, to.size, k), (e.tilt + to.tilt * k).min(e.tilt.max(0.62)));
            }
        }
        (f.look[0], f.look[1]) = (f.look[0] + m.look[0] * k, f.look[1] + m.look[1] * k);
        f.smile += (m.smile - REST.smile) * k;
        // Redder than that, cheeks look like stickers.
        f.blush = (f.blush * lerp(1.0, m.blush / REST.blush, k)).min(f.blush.max(1.3));
        f.pupil *= lerp(1.0, m.pupil, k);
        // One brow at a time: what the act means counts.
        let brow = m.brow * k * plain * (1.0 - f.brow).max(0.0);
        f.worry += (m.worry - f.worry) * brow / (brow + f.brow).max(1e-3);
        f.brow += brow;
        (f.tears, f.tongue, f.heavy) = (f.tears.max(m.tears * k), f.tongue.max(m.tongue * k), f.heavy.max(m.heavy * k));
        f.purse = f.purse.max(m.purse * k);
        p.beak = p.beak.max(self.beak * k);
    }
    pub fn mix(&self, o: &Mien, t: f32) -> Mien {
        Mien { face: self.face.mix(&o.face, t), beak: lerp(self.beak, o.beak, t), cheek: [0, 1].map(|i| lerp(self.cheek[i], o.cheek[i], t)) }
    }
    /// The same feeling, weaker (down to 0: calm) or stronger (up to 1.3). A sign for an eye needs half of it at least.
    pub fn strong(self, k: f32) -> Mien {
        let k = k.clamp(0.0, 1.3);
        let (a, b) = (CALM, self);
        let f = |a: f32, b: f32, lo: f32, hi: f32| lerp(a, b, k).clamp(lo.min(a).min(b), hi.max(a).max(b));
        let mut m = b;
        for (e, s) in m.face.eye.iter_mut().zip(b.face.eye) {
            let goal = match s.style {
                Style::Plain => s,
                _ if k >= 0.5 => Eye { size: f(1.0, s.size, 0.8, 1.2), ..s },
                Style::Heart => Eye { lower: 0.6, size: 1.05, ..Eye::OPEN },
                Style::Spiral => Eye { upper: 0.2, lower: 0.5, ..Eye::OPEN },
                Style::Squeeze => Eye { upper: -0.2, lower: 0.4, ..Eye::OPEN },
            };
            *e = goal;
            if goal.style == Style::Plain {
                e.upper = f(1.0, goal.upper, -0.74, 1.25);
                e.lower = f(1.0, goal.lower, -0.74, 1.25);
                e.size = f(1.0, goal.size, 0.85, 1.2);
                e.tilt = f(0.0, goal.tilt, -0.5, 0.5);
            }
        }
        let (p, q) = (&a.face, &b.face);
        m.face.blush = f(p.blush, q.blush, 0.0, 2.0);
        m.face.smile = f(p.smile, q.smile, -1.0, 1.1);
        m.face.brow = f(p.brow, q.brow, 0.0, 1.0);
        m.face.worry = f(p.worry, q.worry, -1.0, 1.0);
        m.face.pupil = f(p.pupil, q.pupil, 0.5, 1.4);
        m.face.cross = f(p.cross, q.cross, 0.0, 3.0);
        m.face.tears = f(p.tears, q.tears, 0.0, 1.0);
        m.face.tongue = f(p.tongue, q.tongue, 0.0, 1.0);
        m.face.wry = f(p.wry, q.wry, -1.0, 1.0);
        m.face.heavy = f(p.heavy, q.heavy, 0.0, 1.0);
        m.face.purse = f(p.purse, q.purse, 0.0, 1.0);
        m.beak = f(a.beak, b.beak, 0.0, 1.0);
        m.cheek = b.cheek.map(|c| f(0.0, c, 0.0, 1.0));
        m
    }
    /// Looks there instead: right and up in the picture, -1 to 1.
    #[inline(never)]
    pub fn looking(mut self, right: f32, up: f32) -> Mien {
        self.face.look = [right, up];
        self
    }
    /// With nothing said about the beak, for `under` in an act that has something else to do with it.
    pub fn shut(mut self) -> Mien {
        (self.beak, self.face.tongue, self.face.purse) = (0.0, 0.0, 0.0);
        self
    }
    /// Seen in a mirror.
    pub fn flip(mut self) -> Mien {
        let f = &mut self.face;
        f.eye.swap(0, 1);
        self.cheek.swap(0, 1);
        (f.look[0], f.wry) = (-f.look[0], -f.wry);
        self
    }
}

const fn lids(upper: f32, lower: f32, tilt: f32) -> Eye {
    Eye { upper, lower, tilt, ..Eye::OPEN }
}
const fn wide(upper: f32, lower: f32, size: f32) -> Eye {
    Eye { upper, lower, size, ..Eye::OPEN }
}
const REST: Face = Face::CALM;
const EMPTY: [f32; 2] = [0.0; 2];

/// At peace with the world, and that shows a little at the corners of its beak.
pub const CALM: Mien = Mien { face: REST, beak: 0.0, cheek: EMPTY };
/// Pleased: the cheeks push the lower lids up.
pub const SMILE: Mien = Mien { face: Face { eye: [lids(1.0, 0.66, 0.0); 2], smile: 0.95, blush: 1.05, pupil: 1.08, ..REST }, beak: 0.04, cheek: EMPTY };
/// Beaming, with an open beak.
pub const HAPPY: Mien = Mien { face: Face { eye: [wide(1.04, 0.80, 1.05); 2], smile: 1.0, blush: 1.15, pupil: 1.2, ..REST }, beak: 0.55, cheek: EMPTY };
/// Laughs out loud.
pub const LAUGH: Mien = Mien { face: Face { eye: [Eye::HAPPY; 2], smile: 1.0, blush: 1.25, ..REST }, beak: 1.0, cheek: EMPTY };
/// Hearts for eyes.
pub const LOVE: Mien = Mien { face: Face { eye: [Eye { size: 1.12, ..Eye::HEART }; 2], smile: 1.0, blush: 1.45, ..REST }, beak: 0.36, cheek: EMPTY };
/// Would like to be somewhere else, and to stay.
pub const SHY: Mien = Mien { face: Face { eye: [lids(0.86, 0.62, 0.16); 2], look: [-0.85, -0.35], smile: 0.6, blush: 1.45, pupil: 1.1, wry: -0.35, purse: 0.35, ..REST }, beak: 0.0, cheek: EMPTY };
/// What is that over there?
pub const CURIOUS: Mien = Mien { face: Face { eye: [wide(1.12, 1.06, 1.10), wide(0.98, 0.98, 0.98)], look: [0.75, 0.5], smile: 0.25, blush: 0.8, pupil: 1.15, purse: 0.5, ..REST }, beak: 0.16, cheek: EMPTY };
/// Something sits on the tip of its beak.
pub const SQUINT: Mien = Mien { face: Face { eye: [wide(1.06, 1.0, 1.06); 2], look: [0.0, -0.30], cross: 1.0, smile: 0.1, blush: 0.9, ..REST }, beak: 0.10, cheek: EMPTY };
/// Oh! And its beak is as round as that.
pub const SURPRISED: Mien = Mien { face: Face { eye: [wide(1.12, 1.10, 1.08); 2], smile: -0.45, blush: 0.7, pupil: 0.72, purse: 0.9, ..REST }, beak: 0.60, cheek: EMPTY };
/// Its heart stood still.
pub const STARTLED: Mien = Mien { face: Face { eye: [wide(1.22, 1.16, 1.14); 2], smile: -0.8, blush: 0.25, brow: 1.0, worry: 1.0, pupil: 0.5, wry: 0.15, ..REST }, beak: 0.85, cheek: EMPTY };
/// Held by the cheek on the right of the picture (`flip` for the other one), and that is fun; see `pulled`.
pub const PINCHED: Mien = Mien { face: Face { eye: [lids(1.0, -0.72, 0.0), wide(1.10, 0.94, 1.08)], look: [0.85, 0.0], smile: 0.9, blush: 1.4, pupil: 1.12, wry: 0.7, ..REST }, beak: 0.30, cheek: EMPTY };
/// So be it. Hangs in the air and has stopped to mind.
pub const RESIGNED: Mien = Mien { face: Face { eye: [lids(0.20, 0.82, 0.14); 2], look: [0.0, 0.1], smile: 0.0, blush: 0.95, heavy: 0.6, ..REST }, beak: 0.0, cheek: EMPTY };
/// Monday morning: its eyes roll up under the lids.
pub const MONDAY: Mien = Mien { face: Face { eye: [lids(0.30, 0.94, 0.08), lids(0.20, 0.94, 0.08)], look: [0.35, 1.0], smile: -0.6, blush: 0.35, wry: 0.55, heavy: 0.8, ..REST }, beak: 0.10, cheek: EMPTY };
/// The world goes round.
pub const DIZZY: Mien = Mien { face: Face { eye: [Eye::DIZZY; 2], smile: -0.1, blush: 0.6, tongue: 1.0, wry: 0.9, ..REST }, beak: 0.42, cheek: EMPTY };
/// Can hardly keep its eyes open: both lids are heavy, and one hangs a little lower still.
pub const SLEEPY: Mien = Mien { face: Face { eye: [Eye::SLEEPY, Eye { upper: -0.19, ..Eye::SLEEPY }], look: [0.0, -0.2], smile: -0.6, blush: 1.0, heavy: 1.0, ..REST }, beak: 0.0, cheek: EMPTY };
/// Has waited for you for some hours, and does not feel like anything. Its mood wears this face (mood.rs).
pub const LOW: Mien = Mien { face: Face { eye: [lids(0.36, 0.90, 0.24); 2], look: [0.0, -0.35], smile: -0.40, blush: 0.40, pupil: 0.85, ..REST }, beak: 0.0, cheek: EMPTY };
/// At the height of a yawn (see `yawn`).
pub const YAWN: Mien = Mien { face: Face { eye: [lids(-0.10, 0.36, 0.20); 2], smile: -0.4, blush: 0.9, tears: 0.7, purse: 0.4, ..REST }, beak: 1.0, cheek: EMPTY };
/// Its eyes have fallen shut because this is so good. (Fast asleep they look the same, but nobody glows like that then.)
pub const BLISS: Mien = Mien { face: Face { eye: [Eye::ASLEEP; 2], smile: 1.0, blush: 1.55, ..REST }, beak: 0.14, cheek: EMPTY };
/// Fast asleep, its beak not quite shut.
pub const ASLEEP: Mien = Mien { face: Face { eye: [Eye::ASLEEP; 2], smile: 0.35, blush: 0.95, ..REST }, beak: 0.08, cheek: EMPTY };
/// Did nothing, and is told off for it: big wet eyes.
pub const WRONGED: Mien = Mien { face: Face { eye: [Eye { size: 1.10, ..lids(0.94, 1.0, 0.24) }; 2], look: [0.0, 0.35], smile: -1.0, blush: 1.1, brow: 1.0, worry: 1.0, pupil: 1.3, tears: 1.0, purse: 0.4, ..REST }, beak: 0.0, cheek: EMPTY };
/// Hangs its head.
pub const SAD: Mien = Mien { face: Face { eye: [Eye::SAD; 2], look: [0.0, -0.9], smile: -0.85, blush: 0.3, brow: 0.9, worry: 1.0, ..REST }, beak: 0.0, cheek: EMPTY };
/// In a huff, cheeks full of air.
pub const HUFFY: Mien = Mien { face: Face { eye: [lids(0.56, 0.90, -0.34); 2], smile: -0.7, blush: 1.4, brow: 1.0, worry: -1.0, purse: 0.5, ..REST }, beak: 0.0, cheek: [0.8; 2] };
/// Has done something splendid, and knows it.
pub const SMUG: Mien = Mien { face: Face { eye: [lids(0.30, 0.86, -0.04); 2], look: [0.8, 0.05], smile: 1.0, blush: 1.1, wry: 0.45, ..REST }, beak: 0.05, cheek: EMPTY };
/// Smells something good.
pub const CRAVING: Mien = Mien { face: Face { eye: [wide(1.06, 0.92, 1.08); 2], look: [0.0, -0.2], smile: 0.8, blush: 1.2, pupil: 1.35, tongue: 1.0, ..REST }, beak: 0.20, cheek: EMPTY };
/// With a full beak (see `chewing`).
pub const CHEWING: Mien = Mien { face: Face { eye: [lids(0.95, 0.30, 0.0); 2], look: [0.0, 0.2], smile: 0.75, blush: 1.2, wry: 0.7, ..REST }, beak: 0.12, cheek: [0.9, 0.15] };
/// Nothing left in it: hungry, or worn out.
pub const LISTLESS: Mien = Mien { face: Face { eye: [lids(0.12, 0.84, 0.30); 2], look: [0.0, -0.5], smile: -0.6, blush: 0.12, heavy: 0.7, ..REST }, beak: 0.06, cheek: EMPTY };
/// Between you and me.
pub const WINK: Mien = Mien { face: Face { eye: [Eye::HAPPY, wide(1.04, 0.84, 1.04)], smile: 1.0, blush: 1.2, pupil: 1.1, tongue: 0.95, wry: 0.3, ..REST }, beak: 0.16, cheek: EMPTY };
/// Has no words for this.
pub const SPEECHLESS: Mien = Mien { face: Face { eye: [lids(0.06, 0.22, 0.0); 2], smile: -0.25, blush: 0.6, ..REST }, beak: 0.0, cheek: EMPTY };
/// Moved, close to tears of joy.
pub const TOUCHED: Mien = Mien { face: Face { eye: [wide(1.02, 0.88, 1.10); 2], look: [0.0, 0.2], smile: 0.8, blush: 1.3, brow: 0.8, worry: 1.0, pupil: 1.35, tears: 0.8, ..REST }, beak: 0.10, cheek: EMPTY };
/// Tickled, or something is about to go wrong: > <
pub const TICKLED: Mien = Mien { face: Face { eye: [Eye::SQUEEZE; 2], smile: 1.0, blush: 1.3, ..REST }, beak: 0.5, cheek: EMPTY };
/// All of its mind is on one thing; the tip of its tongue helps.
pub const KEEN: Mien = Mien { face: Face { eye: [lids(0.60, 0.88, -0.17); 2], smile: 0.35, blush: 0.9, tongue: 0.9, wry: 0.6, ..REST }, beak: 0.05, cheek: EMPTY };

/// All of them by name.
pub const ALL: [(&str, Mien); 31] = [
    ("calm", CALM), ("smile", SMILE), ("happy", HAPPY), ("laugh", LAUGH), ("love", LOVE), ("shy", SHY), ("curious", CURIOUS), ("squint", SQUINT),
    ("surprised", SURPRISED), ("startled", STARTLED), ("pinched", PINCHED), ("resigned", RESIGNED), ("monday", MONDAY),
    ("dizzy", DIZZY), ("sleepy", SLEEPY), ("yawn", YAWN), ("bliss", BLISS), ("asleep", ASLEEP), ("wronged", WRONGED), ("low", LOW), ("sad", SAD), ("huffy", HUFFY),
    ("smug", SMUG), ("craving", CRAVING), ("chewing", CHEWING), ("listless", LISTLESS), ("wink", WINK), ("speechless", SPEECHLESS),
    ("touched", TOUCHED), ("tickled", TICKLED), ("keen", KEEN),
];

pub fn by_name(name: &str) -> Option<Mien> {
    ALL.iter().find(|m| m.0 == name).map(|m| m.1)
}

/// Pulled by the cheek on the right of the picture, `s` from 0 to 1. The flesh pushes the lower lid of that eye up until
/// it laughs; the other one looks on: so long is my cheek? At the end of the rubber band the eye is squeezed shut: >
pub fn pulled(s: f32) -> Mien {
    let mut m = CALM.mix(&PINCHED, smooth(0.0, 0.45, s) * 0.70 + 0.30);
    let far = smooth(0.4, 1.0, s);
    m.face.look = [0.55 + 0.45 * s, 0.0];
    (m.beak, m.face.wry, m.face.blush) = (m.beak + 0.22 * far, m.face.wry + 0.3 * far, m.face.blush + 0.15 * far);
    if s > 0.72 {
        m.face.eye[0] = Eye { size: 0.95, ..Eye::SQUEEZE };
    }
    m
}
/// A whole yawn, `k` from 0 to 1: draws breath, holds it wide open, and smacks its beak.
pub fn yawn(k: f32) -> Mien {
    let up = smooth(0.0, 0.38, k) * smooth(0.86, 0.66, k);
    let mut m = SLEEPY.mix(&YAWN, up);
    m.beak = lerp(0.06, 1.0, up) + 0.10 * smooth(0.86, 0.90, k) * smooth(0.96, 0.92, k);
    m.face.tears = 0.8 * smooth(0.45, 0.70, k);
    m
}
/// Falls asleep, `k` from 0 (wide awake) to 1 (fast asleep). Around 0.6 it can hardly keep its eyes open. On the way there the
/// outer corners of the lids hang first: half shut and straight, an eye is not sleepy but has seen enough of you.
pub fn drowsy(k: f32) -> Mien {
    if k >= 0.6 {
        return SLEEPY.mix(&ASLEEP, (k - 0.6) / 0.4);
    }
    let mut m = CALM.mix(&SLEEPY, k / 0.6);
    let soon = smooth(0.0, 0.3, k);
    m.face.heavy = soon;
    m.face.eye.iter_mut().for_each(|e| e.tilt = soon * lerp(0.40, Eye::SLEEPY.tilt, k / 0.6));
    m
}
/// Chews, about twice a second; the mouthful goes from one cheek to the other.
pub fn chewing(t: f32) -> Mien {
    let mut m = CHEWING;
    let side = (t * 0.5 * TAU).cos();
    m.beak = 0.03 + 0.13 * (0.5 - 0.5 * (t * 2.1 * TAU).cos());
    m.face.wry = 0.7 * side;
    m.cheek = [0.52 + 0.40 * side, 0.52 - 0.40 * side];
    m
}
/// Laughs in peals.
pub fn laughing(t: f32) -> Mien {
    let mut m = LAUGH;
    m.beak = 0.68 + 0.32 * (t * 4.2 * TAU).cos();
    m
}
/// The spirals turn.
pub fn dizzy(t: f32) -> Mien {
    let mut m = DIZZY;
    m.face.eye.iter_mut().for_each(|e| e.tilt = t * -3.6);
    m.face.wry = 0.9 * (t * 0.45 * TAU).cos();
    m
}
/// Fights with its tears: the lower lip trembles.
pub fn sobbing(t: f32) -> Mien {
    let mut m = WRONGED;
    m.beak = 0.05 + 0.05 * (t * 7.0 * TAU).sin() * smooth(0.2, 0.9, (t * 0.7 * TAU).sin());
    m.face.smile = -0.92 + 0.08 * (t * 5.0 * TAU).sin();
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(m: &Mien) -> Vec<f32> {
        let f = &m.face;
        let mut v = vec![m.cheek[0], m.cheek[1], m.beak, f.smile, f.brow, f.brow * f.worry * 0.5, f.blush * 0.4, f.look[0] * 0.5, f.look[1] * 0.5, f.cross, f.tears, f.tongue, f.wry * 0.5, f.heavy * 0.5, f.purse * 0.5];
        v.extend(f.eye.iter().flat_map(|e| [e.upper, e.lower, e.size * 2.0, e.tilt, e.style as u8 as f32 * 2.0]));
        v
    }

    /// Whoever looks for one of them finds that one, and no two faces mean different things and look the same.
    #[test]
    fn every_mien_is_its_own() {
        for (i, (name, m)) in ALL.iter().enumerate() {
            assert_eq!(by_name(name), Some(*m));
            for (other, o) in &ALL[..i] {
                let far: f32 = numbers(m).iter().zip(numbers(o)).map(|(a, b)| (a - b).abs()).sum();
                assert!(name != other && far > 0.8, "{name} and {other} are too much alike: {far}");
            }
        }
    }

    /// Other white ducks always have eyebrows. Ours has them only when it means it.
    #[test]
    fn few_faces_have_brows() {
        let brows = ALL.iter().filter(|m| m.1.face.brow > 0.0).count();
        assert!(CALM.face.brow == 0.0 && brows * 3 <= ALL.len(), "{brows} of {}", ALL.len());
    }

    #[test]
    fn miens_can_be_weaker_stronger_and_mirrored() {
        for (name, m) in ALL {
            assert_eq!(m.flip().flip(), m, "{name}");
            let mut p = Pose::default();
            m.on(&mut p, 1.0);
            let worn = Mien { face: p.face, beak: p.beak, cheek: p.cheek };
            assert!(numbers(&worn).iter().zip(numbers(&m)).all(|(a, b)| (a - b).abs() < 1e-5), "{name}");
            for k in 0..=26 {
                let s = m.strong(k as f32 * 0.05);
                let f = &s.face;
                assert!((0.0..=1.0).contains(&s.beak) && (0.0..=2.0).contains(&f.blush) && f.smile.abs() <= 1.1 && f.worry.abs() <= 1.0, "{name} {k}");
                assert!(f.eye.iter().all(|e| e.upper.abs() <= 1.25 && e.lower.abs() <= 1.25 && (0.8..=1.2).contains(&e.size)), "{name} {k}");
                if k == 0 {
                    assert!(f.eye.iter().all(|e| e.style == Style::Plain) && f.brow == 0.0 && f.cross == 0.0 && s.beak == 0.0 && s.cheek == [0.0; 2], "{name}");
                }
            }
        }
    }
}
