//! The pictures on its postcards, painted by a few rules for every spot of them. Whoever is on them is a list of strokes:
//! shapes one after the other, each with its colour.
use crate::canvas::{capsule, drop, melt, Px};
use crate::util::{lerp, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Picture {
    Evening,
    Turtle,
    Clouds,
    Rain,
    Leaf,
    Soup,
    Ducks,
}

impl Picture {
    /// What fits the words on the card.
    pub fn of(words: &str) -> Self {
        let all = [("龟", Picture::Turtle), ("云", Picture::Clouds), ("雨", Picture::Rain), ("荷", Picture::Leaf), ("汤", Picture::Soup), ("野鸭", Picture::Ducks)];
        all.iter().find(|p| words.contains(p.0)).map_or(Picture::Evening, |p| p.1)
    }
    /// Where the postmark goes: at the left (-1) or right, wherever the sky is empty; and its ink.
    pub fn mark(self) -> (f32, u32) {
        match self {
            Picture::Evening => (1.0, 0xFFF7EC),
            Picture::Turtle => (-1.0, 0x4F8574),
            Picture::Clouds => (1.0, 0x4C7FA8),
            Picture::Rain => (-1.0, 0xF2F7F8),
            Picture::Leaf => (1.0, 0xC9788A),
            Picture::Soup => (1.0, 0xF3DDBE),
            Picture::Ducks => (1.0, 0xA9793A),
        }
    }
}

/// A shape in the units of its figure: right, down.
#[derive(Clone, Copy)]
enum Shape {
    /// Its middle and its radii.
    Oval([f32; 4]),
    /// From one place to another, and half its thickness.
    Rod([f32; 5]),
    /// The same, thick where it begins and thin at its end: a wing, a neck.
    Limb([f32; 6]),
    /// Everything on one side of a line: where x * right + y * down + c is below 0.
    Side([f32; 3]),
    /// What was painted last, once more.
    Again,
    /// No shape: remembers the last one, so much smaller, for `inside`.
    Keep(f32),
}
/// How a shape goes together with those before it, back to the last one with a colour.
#[derive(Clone, Copy)]
enum With {
    Or,
    /// With a soft transition, so wide.
    Melt(f32),
    And,
    Cut,
    Inside,
}
#[derive(Clone, Copy)]
struct Stroke {
    shape: Shape,
    with: With,
    /// Nothing is painted yet while `a`, its opacity, is 0.
    tone: u32,
    a: f32,
    /// Painted so much larger than it is drawn; how wide its edge is if that is soft (in the units of the picture).
    more: f32,
    edge: f32,
}

const fn of(shape: Shape) -> Stroke {
    Stroke { shape, with: With::Or, tone: 0, a: 0.0, more: 0.0, edge: 0.0 }
}
const fn oval(x: f32, y: f32, w: f32, h: f32) -> Stroke {
    of(Shape::Oval([x, y, w, h]))
}
const fn dot(x: f32, y: f32, r: f32) -> Stroke {
    oval(x, y, r, r)
}
const fn rod(x: f32, y: f32, to_x: f32, to_y: f32, r: f32) -> Stroke {
    of(Shape::Rod([x, y, to_x, to_y, r]))
}
const fn limb(x: f32, y: f32, to_x: f32, to_y: f32, thick: f32, thin: f32) -> Stroke {
    of(Shape::Limb([x, y, to_x, to_y, thick, thin]))
}
const fn side(x: f32, y: f32, c: f32) -> Stroke {
    of(Shape::Side([x, y, c]))
}
const fn keep(less: f32) -> Stroke {
    of(Shape::Keep(less))
}
const AGAIN: Stroke = of(Shape::Again);

impl Stroke {
    const fn tone(self, tone: u32, a: f32) -> Self {
        Stroke { tone, a, ..self }
    }
    const fn more(self, more: f32) -> Self {
        Stroke { more, ..self }
    }
    const fn soft(self, edge: f32) -> Self {
        Stroke { edge, ..self }
    }
    const fn melt(self, k: f32) -> Self {
        Stroke { with: With::Melt(k), ..self }
    }
    const fn and(self) -> Self {
        Stroke { with: With::And, ..self }
    }
    const fn cut(self) -> Self {
        Stroke { with: With::Cut, ..self }
    }
    const fn inside(self) -> Self {
        Stroke { with: With::Inside, ..self }
    }
}

/// Instead of a colour: the light on it at this spot, and the line around it. `a` is how bright then.
const LIT: u32 = 1 << 24;
const LINE: u32 = LIT + 1;

/// The duck, seen from its side. Around it: 1 is from between its feet and its eyes down to the ground.
const DUCK: &[Stroke] = &[
    oval(0.0, 0.93, 1.0, 0.10).tone(0x2E4A48, 0.28),
    rod(-0.22, 0.70, -0.19, 0.90, 0.07), rod(-0.19, 0.90, -0.02, 0.92, 0.05).tone(0xF98A34, 1.0),
    rod(0.10, 0.70, 0.13, 0.90, 0.07), rod(0.13, 0.90, 0.30, 0.92, 0.05).tone(0xF98A34, 1.0),
    // White on whatever is behind it: a thin line of tan, shade below.
    oval(-0.06, 0.36, 0.74, 0.50), rod(-0.50, 0.30, -0.86, -0.04, 0.15), oval(0.20, -0.40, 0.62, 0.56),
    rod(0.0, 0.25, 0.12, -0.20, 0.50).more(0.055).tone(0xB99D76, 0.85), AGAIN.tone(0xFFFDF8, 1.0), keep(0.03),
    side(-0.12, -1.0, 0.62).inside().tone(0xEBDFCB, 0.9), oval(-0.24, 0.02, 0.42, 0.13).inside().tone(0xF5ECDD, 0.8),
    // Three flicks of apricot: tail, wing, top.
    rod(-0.80, 0.02, -0.90, -0.12, 0.105).tone(0xFFBC7E, 1.0),
    rod(-0.02, 0.24, -0.36, 0.44, 0.17).more(0.03).tone(0xD3BE9C, 0.8), AGAIN.tone(0xFFFAF2, 1.0), side(1.0, 0.0, 0.30).and().tone(0xFFC993, 1.0),
    rod(0.14, -0.92, 0.16, -1.10, 0.055), rod(0.16, -1.10, 0.28, -1.20, 0.050), rod(0.28, -1.20, 0.37, -1.10, 0.045).tone(0xFFB877, 1.0),
    oval(0.44, -0.17, 0.14, 0.085).tone(0xFF9C98, 0.75),
    oval(0.88, -0.26, 0.27, 0.125).tone(0xFF9A3C, 1.0), oval(0.84, -0.19, 0.20, 0.060).tone(0xEC7426, 1.0),
    oval(0.52, -0.46, 0.080, 0.110).tone(0x2A1512, 1.0), oval(0.50, -0.50, 0.030, 0.038).tone(0xFFFFFF, 1.0),
];
/// The same from behind: what is painted before its right wing, and after it.
const BACK: &[Stroke] = &[
    oval(0.0, 0.42, 0.88, 0.68), oval(0.0, -0.40, 0.70, 0.62), rod(-0.12, -0.20, -0.12, 0.30, 0.56), rod(0.12, -0.20, 0.12, 0.30, 0.56).more(0.06).tone(LINE, 1.0),
    rod(-0.76, 0.26, -0.92, 0.62, 0.14).more(0.06).tone(LINE, 1.0), AGAIN.tone(LIT, 0.97),
];
const BACK_ON_TOP: &[Stroke] = &[
    oval(0.0, 0.42, 0.88, 0.68), oval(0.0, -0.40, 0.70, 0.62), rod(-0.12, -0.20, -0.12, 0.30, 0.56), rod(0.12, -0.20, 0.12, 0.30, 0.56).tone(LIT, 1.0),
    // Two flicks of apricot: its tail, and the one on top.
    rod(0.0, 0.56, 0.02, 0.36, 0.13).tone(LIT, 1.04), rod(0.02, 0.34, 0.10, 0.26, 0.09).tone(0xFFB877, 1.0),
    rod(0.0, -0.98, 0.02, -1.16, 0.075), rod(0.02, -1.16, 0.15, -1.27, 0.065), rod(0.15, -1.27, 0.24, -1.17, 0.055).tone(0xFFB877, 1.0),
];
/// Its right wing hangs down; it reaches up.
const WING_DOWN: &[Stroke] = &[rod(0.76, 0.22, 0.92, 0.62, 0.15).more(0.06).tone(LINE, 1.0), AGAIN.tone(LIT, 0.97), dot(0.92, 0.62, 0.29).and().tone(0xFFB877, 1.0)];
const WING_UP: &[Stroke] = &[limb(0.88, -0.10, 1.127, -0.718, 0.30, 0.215).more(0.06).tone(LINE, 1.0), AGAIN.tone(LIT, 0.97), dot(1.127, -0.718, 0.29).and().tone(0xFFB877, 1.0)];

/// A bundle on a stick, on the ground.
const BUNDLE: &[Stroke] = &[
    rod(-0.13, 0.045, 0.10, -0.005, 0.0065).tone(0x6E4B4A, 1.0),
    rod(0.0, -0.035, -0.024, -0.066, 0.011), rod(0.0, -0.035, 0.024, -0.066, 0.011).tone(0xB9454E, 1.0),
    oval(0.0, 0.0, 0.058, 0.046).tone(0xC44A50, 1.0),
];
const ITS_DOTS: &[Stroke] = &[
    dot(-0.028, 0.008, 0.0065).tone(0xFFE9CC, 1.0), dot(0.006, -0.016, 0.0065).tone(0xFFE9CC, 1.0),
    dot(0.032, 0.012, 0.0065).tone(0xFFE9CC, 1.0), dot(0.0, 0.028, 0.0065).tone(0xFFE9CC, 1.0),
];
/// It looks to the right, and says nothing.
const TURTLE: &[Stroke] = &[
    rod(-0.105, 0.02, -0.093, 0.085, 0.030).tone(0x9DB568, 1.0), rod(0.085, 0.02, 0.097, 0.085, 0.030).tone(0x9DB568, 1.0),
    rod(-0.15, 0.045, -0.205, 0.062, 0.012).tone(0x9DB568, 1.0),
    rod(0.11, 0.0, 0.205, -0.070, 0.030).tone(0xA9C172, 1.0), oval(0.225, -0.085, 0.054, 0.046).tone(0xB4CB7C, 1.0),
    oval(0.240, -0.094, 0.0095, 0.012).tone(0x34402A, 1.0), rod(0.248, -0.066, 0.268, -0.071, 0.003).tone(0x5F7440, 1.0),
    oval(-0.02, 0.035, 0.175, 0.165), side(0.0, 1.0, -0.045).and().tone(0x7E8A47, 1.0), keep(0.012),
    oval(-0.115, -0.015, 0.036, 0.0306).inside().tone(0xA5AF62, 1.0), oval(-0.035, -0.055, 0.042, 0.0357).inside().tone(0xA5AF62, 1.0),
    oval(0.052, -0.030, 0.038, 0.0323).inside().tone(0xA5AF62, 1.0), oval(-0.075, 0.018, 0.018, 0.0153).inside().tone(0xA5AF62, 1.0),
    oval(0.008, 0.012, 0.020, 0.017).inside().tone(0xA5AF62, 1.0),
    rod(-0.175, 0.045, 0.135, 0.045, 0.013).tone(0xC3C881, 1.0),
];
/// It sits on the leaf that was promised, and is content.
const MOUSE: &[Stroke] = &[
    oval(0.0, 0.060, 0.115, 0.020).tone(0x4C8A4C, 0.7),
    rod(0.07, 0.048, 0.145, 0.052, 0.0065), rod(0.145, 0.052, 0.185, 0.012, 0.0055).tone(0xE59C95, 1.0),
    oval(0.015, 0.0, 0.088, 0.068).tone(0xB48F74, 1.0), oval(-0.026, 0.024, 0.050, 0.042).tone(0xF7E8D5, 1.0),
    dot(-0.022, -0.106, 0.037).tone(0xA17D62, 1.0), dot(-0.024, -0.103, 0.0237).tone(0xF7B4B0, 1.0),
    dot(-0.104, -0.098, 0.033).tone(0xA17D62, 1.0), dot(-0.106, -0.095, 0.0211).tone(0xF7B4B0, 1.0),
    oval(-0.066, -0.050, 0.064, 0.054).tone(0xC6A286, 1.0), oval(-0.096, -0.032, 0.034, 0.027).tone(0xF7E8D5, 1.0),
    dot(-0.128, -0.042, 0.0105).tone(0xE77F7C, 1.0), dot(-0.080, -0.064, 0.0105).tone(0x3A2620, 1.0),
];
/// The fire under the pot, the pot of the aunt, and what may go into it: round leaves, long ones, and one like a feather.
const LOGS: &[Stroke] = &[rod(1.10, 0.955, 0.73, 0.905, 0.021).tone(0x643C2D, 1.0), rod(0.70, 0.955, 1.07, 0.905, 0.021).tone(0x7A4C36, 1.0)];
const POT: &[Stroke] = &[
    oval(0.0, 0.0, 0.30, 0.225), side(0.0, -1.0, -0.090).and().tone(0x3A3E50, 1.0), side(0.0, -1.0, 0.13).and().soft(0.12).tone(0xD0733F, 0.85),
    oval(-0.17, 0.0, 0.035, 0.085).soft(0.04).tone(0x7079A0, 0.6),
    oval(0.0, -0.092, 0.315, 0.056).tone(0x565D76, 1.0), oval(0.0, -0.095, 0.278, 0.041).tone(0xDCC974, 1.0), oval(0.05, -0.086, 0.16, 0.019).tone(0xF1E5A8, 0.8),
];
const HERBS: &[Stroke] = &[
    rod(0.77, 0.52, 0.735, 0.35, 0.0075).tone(0x7FB062, 1.0),
    dot(0.695, 0.385, 0.036).tone(0x5E9A55, 1.0), dot(0.695, 0.381, 0.028).tone(0x97CF78, 1.0),
    dot(0.785, 0.400, 0.034).tone(0x5E9A55, 1.0), dot(0.785, 0.396, 0.0265).tone(0x97CF78, 1.0),
    dot(0.735, 0.325, 0.044).tone(0x5E9A55, 1.0), dot(0.735, 0.321, 0.0343).tone(0x97CF78, 1.0),
    rod(0.90, 0.52, 0.865, 0.27, 0.0105).tone(0xB5CB5C, 1.0), rod(0.90, 0.52, 0.965, 0.30, 0.0105).tone(0xA3BC4E, 1.0), rod(0.90, 0.52, 0.915, 0.235, 0.0105).tone(0xCBDD74, 1.0),
    rod(1.045, 0.52, 1.085, 0.30, 0.0060).tone(0x7CC3A0, 1.0),
    // This one it knows.
    rod(0.8835, 0.1485, 0.906, 0.1755, 0.00825), rod(0.906, 0.1755, 0.951, 0.1185, 0.00825).tone(0xBFEA8E, 1.0),
];
const BOWL: &[Stroke] = &[
    oval(0.0, 0.0, 0.078, 0.066), side(0.0, -1.0, 0.0).and().tone(0xEAF0F6, 1.0), side(0.0, 1.0, -0.030).and(), side(0.0, -1.0, 0.018).and().tone(0x5478B4, 1.0),
    oval(0.0, 0.0, 0.078, 0.014).tone(0xDCC974, 1.0),
];
/// The aunt is a goose: large, white, busy. The ladle, and she herself; her face, and the scarf on her head: it leaves
/// her face free and is tied under it; the wing that stirs.
const AUNT: &[Stroke] = &[
    rod(0.48, 0.425, 0.74, 0.515, 0.0105).tone(0xC08B58, 1.0),
    oval(0.06, 0.90, 0.35, 0.36), limb(0.185, 0.64, 0.325, 0.28, 0.105, 0.056).melt(0.10), oval(0.340, 0.215, 0.088, 0.078).melt(0.03).more(0.009).tone(0xB99D76, 0.85), AGAIN.tone(0xFFFDF8, 1.0),
];
const HER_HEAD: &[Stroke] = &[
    oval(0.456, 0.236, 0.062, 0.028), dot(0.413, 0.188, 0.026).tone(0xFF9A3C, 1.0), oval(0.450, 0.251, 0.047, 0.0135).tone(0xEC7426, 1.0),
    oval(0.374, 0.200, 0.0125, 0.0175).tone(0x2A1512, 1.0), dot(0.3705, 0.194, 0.0052).tone(0xFFFFFF, 1.0), oval(0.362, 0.246, 0.024, 0.014).tone(0xFF9C98, 0.75),
    limb(0.366, 0.345, 0.386, 0.298, 0.017, 0.009), limb(0.420, 0.338, 0.386, 0.298, 0.017, 0.009), dot(0.386, 0.298, 0.017).tone(0x3F5E97, 1.0), AGAIN.more(-0.007).tone(0x5F86C4, 1.0),
    oval(0.336, 0.210, 0.106, 0.097), dot(0.420, 0.222, 0.088).cut().tone(0x3F5E97, 1.0), AGAIN.more(-0.007).tone(0x5F86C4, 1.0),
];
const HER_WING: &[Stroke] = &[limb(0.245, 0.665, 0.475, 0.462, 0.100, 0.050).more(0.009).tone(0xB99D76, 0.85), AGAIN.tone(0xFFFAF2, 1.0)];
const ITS_FEATHERS: &[Stroke] = &[rod(0.462, 0.500, 0.405, 0.553, 0.0045).tone(0xD3BE9C, 1.0), rod(0.434, 0.474, 0.377, 0.527, 0.0045).tone(0xD3BE9C, 1.0)];
/// A wild duck with a green head; it looks to the right. It has other things to do.
const MALLARD: &[Stroke] = &[
    rod(-0.80, 0.0, -1.08, -0.18, 0.10).tone(0xF4EEE2, 1.0), oval(0.0, 0.10, 0.96, 0.42).tone(0xA98F79, 1.0), oval(0.48, 0.06, 0.48, 0.38).tone(0x84503A, 1.0),
    oval(-0.14, 0.12, 0.60, 0.25).tone(0xDCD1C2, 1.0), oval(-0.84, -0.14, 0.13, 0.08).tone(0x35302F, 1.0),
    // Its neck, with a white ring.
    rod(0.56, -0.12, 0.70, -0.62, 0.19).tone(0x2C7656, 1.0), side(0.25, 1.0, -0.04).and(), side(-0.25, -1.0, -0.06).and().tone(0xFFFDF4, 1.0),
    oval(0.76, -0.74, 0.31, 0.26).tone(0x2F8460, 1.0), oval(0.70, -0.84, 0.15, 0.07).tone(0x6CC596, 0.9), oval(1.12, -0.68, 0.22, 0.085).tone(0xEBB536, 1.0), dot(0.86, -0.78, 0.045).tone(0x1E1A1A, 1.0),
];
/// What our duck has more than others when it swims among them: a wing that waves; the stem of the leaf on its head; the water around it, and
/// a "hello" in the air.
const WAVES: &[Stroke] = &[limb(0.66, 0.36, 1.08, 0.10, 0.22, 0.16).more(0.05).tone(0xB99D76, 0.85), AGAIN.tone(0xFFFDF8, 1.0), dot(1.08, 0.10, 0.24).and().tone(0xFFC993, 1.0)];
const STEM: &[Stroke] = &[oval(0.06, -0.82, 0.30, 0.08).tone(0x7ACB96, 0.8), rod(0.14, -0.96, 0.10, -1.18, 0.045).tone(0x2D7550, 1.0)];
const AFLOAT: &[Stroke] = &[
    oval(-0.02, 0.63, 0.98, 0.055).tone(0xF1F8EC, 0.9),
    rod(1.306, -0.405, 1.489, -0.487, 0.035).tone(0x9A6B34, 0.9), rod(1.32, -0.34, 1.52, -0.34, 0.035).tone(0x9A6B34, 0.9), rod(1.306, -0.275, 1.489, -0.193, 0.035).tone(0x9A6B34, 0.9),
];
/// A heap of balls: a cloud, before its foot is cut flat.
const CLOUD: &[Stroke] = &[dot(-0.30, 0.02, 0.10), dot(-0.17, -0.06, 0.14), dot(0.0, -0.12, 0.18), dot(0.17, -0.05, 0.14), dot(0.30, 0.03, 0.09)];
/// It stands on tiptoe.
const LEGS: &[Stroke] = &[rod(0.905, 0.90, 0.905, 0.940, 0.014).tone(0xF98A34, 1.0), rod(0.985, 0.90, 0.985, 0.940, 0.014).tone(0xF98A34, 1.0)];
/// A small island, and the stem of the leaf that keeps the rain away.
const ISLAND: &[Stroke] = &[
    oval(0.90, 0.905, 0.42, 0.060).tone(0x6F8B6C, 1.0), oval(0.90, 0.893, 0.40, 0.048).tone(0x8CA878, 1.0),
    rod(1.10, 0.90, 1.02, 0.62, 0.012), rod(1.02, 0.62, 0.90, 0.38, 0.012).tone(0x6E9A56, 1.0),
];

/// The spot that is painted now: its place (right, down; the picture is 1 high), the size of a pixel, its colour so far.
struct Brush {
    p: Vec2,
    px: f32,
    c: Vec3,
    /// The colours `LIT` and `LINE`.
    own: [Vec3; 2],
}

fn rgb(v: u32) -> Vec3 {
    Vec3::new((v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32)
}
/// From one colour to the next at the places given.
#[inline(never)]
fn ramp(all: &[(f32, u32)], x: f32) -> Vec3 {
    let i = all.iter().rposition(|a| a.0 <= x).unwrap_or(0).min(all.len() - 2);
    rgb(all[i].1).lerp(rgb(all[i + 1].1), ((x - all[i].0) / (all[i + 1].0 - all[i].0)).clamp(0.0, 1.0))
}
/// Looks like chance, soft from place to place: 0 to 1.
#[inline(never)]
fn noise(p: Vec2) -> f32 {
    let at = |x: f32, y: f32| ((x * 127.1 + y * 311.7).sin() * 43758.547).rem_euclid(1.0);
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (3.0 - 2.0 * f);
    lerp(lerp(at(i.x, i.y), at(i.x + 1.0, i.y), f.x), lerp(at(i.x, i.y + 1.0), at(i.x + 1.0, i.y + 1.0), f.x), f.y)
}
/// How far it is to the edge of an oval with these radii.
fn ellipse(p: Vec2, r: Vec2) -> f32 {
    let k = (p / r).length();
    (k - 1.0) * r.min_element()
}

impl Brush {
    /// Paints a figure. `q`: this spot in the units of the figure, `size`: how large they are. Gives back how far it is to the
    /// edge of its last shape.
    #[inline(never)]
    fn draw(&mut self, q: Vec2, size: f32, all: &[Stroke]) -> f32 {
        let (mut d, mut kept, mut waits) = (0.0f32, 0.0f32, false);
        for s in all {
            let e = match s.shape {
                Shape::Oval([x, y, w, h]) => ellipse(q - Vec2::new(x, y), Vec2::new(w, h)),
                Shape::Rod([x, y, to_x, to_y, r]) => capsule(q, Vec2::new(x, y), Vec2::new(to_x, to_y), r),
                Shape::Limb([x, y, to_x, to_y, thick, thin]) => {
                    let (from, way) = (q - Vec2::new(x, y), Vec2::new(to_x - x, to_y - y));
                    let far = way.length();
                    drop(Vec2::new(way.perp_dot(from), -way.dot(from)) / far, thick, thin, far)
                }
                Shape::Side([x, y, c]) => q.x * x + q.y * y + c,
                Shape::Again => d,
                Shape::Keep(less) => {
                    kept = d + less;
                    continue;
                }
            };
            d = match s.with {
                With::Or if waits => d.min(e),
                With::Or => e,
                With::Melt(k) => melt(d, e, k),
                With::And => d.max(e),
                With::Cut => d.max(-e),
                With::Inside => kept.max(e),
            };
            waits = s.a == 0.0;
            if !waits {
                let (c, a) = if s.tone < LIT { (rgb(s.tone), s.a) } else { (self.own[(s.tone - LIT) as usize] * s.a, 1.0) };
                self.lay((d - s.more) * size, if s.edge > 0.0 { s.edge } else { self.px }, c, a);
            }
        }
        d
    }
    /// The same around `at`; it looks to the other side when `way` is -1. Nothing of it is further away than `far`.
    #[inline(never)]
    fn figure(&mut self, at: Vec2, size: f32, way: f32, far: f32, all: &[Stroke]) {
        let q = (self.p - at) * Vec2::new(way, 1.0) / size;
        if q.length() < far {
            self.draw(q, size, all);
        }
    }

    /// Fills a shape: `d` is the distance to its edge, inside it is below 0.
    fn fill(&mut self, d: f32, tone: u32, a: f32) {
        self.soft(d, self.px, tone, a);
    }
    #[inline(never)]
    fn soft(&mut self, d: f32, edge: f32, tone: u32, a: f32) {
        self.lay(d, edge, rgb(tone), a);
    }
    fn lay(&mut self, d: f32, edge: f32, c: Vec3, a: f32) {
        self.c = self.c.lerp(c, (0.5 - d / edge).clamp(0.0, 1.0) * a);
    }

    /// Lines of light on the water: where, and half their length.
    #[inline(never)]
    fn gleams(&mut self, all: &[(f32, f32, f32)], tone: u32) {
        for &(x, y, w) in all {
            self.fill(ellipse(self.p - Vec2::new(x, y), Vec2::new(w, 0.0055)), tone, 0.8);
        }
    }
    /// Reeds in a row, their feet at `y`; `lean` bends them.
    #[inline(never)]
    fn reeds(&mut self, from: f32, to: f32, y: f32, tall: f32, n: i32, tone: u32, lean: f32) {
        for i in 0..n {
            let u = i as f32 / (n - 1).max(1) as f32;
            let long = tall * (0.62 + 0.38 * (i as f32 * 2.7).sin().abs());
            let x = lerp(from, to, u) + 0.012 * (i as f32 * 5.1).sin();
            let up = (y - self.p.y) / long;
            if (0.0..1.0).contains(&up) {
                let bent = x + (lean + 0.05 * (i as f32 * 1.9).sin()) * up * up;
                self.fill((self.p.x - bent).abs() - 0.0085 * (1.0 - up * up), tone, 1.0);
            }
            if i % 3 == 1 {
                // A bulrush.
                let top = Vec2::new(x + lean * 0.8, y - long * 1.02);
                self.fill(capsule(self.p, top, top + Vec2::new(-0.004, 0.055), 0.0125), 0x6B4030, 1.0);
                self.fill(capsule(self.p, top + Vec2::Y * 0.05, Vec2::new(x, y), 0.0035), tone, 1.0);
            }
        }
    }
    /// The flower of a lotus; `at`: where its petals meet.
    #[inline(never)]
    fn lotus(&mut self, at: Vec2, size: f32) {
        let q = (self.p - at) / size;
        if q.length() > 1.2 {
            return;
        }
        for (k, tone) in [(-3, 0xEE8FA6), (3, 0xEE8FA6), (-2, 0xF7AEBE), (2, 0xF7AEBE), (-1, 0xFFC9D3), (1, 0xFFC9D3), (0, 0xFFE3E6)] {
            let (s, c) = (k as f32 * 0.42).sin_cos();
            // A petal: broad in the middle, a point at its end.
            let (along, across) = (q.x * s - q.y * c, q.x * c + q.y * s);
            self.fill((across.abs() - 0.24 * (along * 3.0).clamp(0.0, PI).sin().max(0.0).sqrt()).max(-along).max(along - 1.03) * size, tone, 1.0);
        }
    }
    /// A question mark, for things it does not know.
    #[inline(never)]
    fn asks(&mut self, at: Vec2, size: f32) {
        let q = (self.p - at) / size;
        let v = Vec2::new;
        let up = q - v(0.0, -0.24);
        // Three quarters of a ring, and what hangs from it.
        let ring = ((up.length() - 0.27).abs() - 0.10).max(-(up.x.max(-up.y)));
        let d = ring.min(capsule(q, v(0.0, 0.03), v(0.0, 0.17), 0.10)).min((q - v(0.0, 0.46)).length() - 0.12);
        self.fill(d * size, 0xFFE7B4, 1.0);
    }

    /// The duck, seen from its side.
    fn duck(&mut self, at: Vec2, size: f32, way: f32) {
        self.figure(at, size, way, 1.6, DUCK);
    }
    /// The duck from behind, with one of its wings. `tones`: the side in the shade (left), the side in the light, the line around it.
    #[inline(never)]
    fn back(&mut self, at: Vec2, size: f32, tones: [u32; 3], wing: &[Stroke]) {
        let q = (self.p - at) / size;
        self.own = [ramp(&[(0.0, tones[0]), (1.0, tones[1])], smooth(-0.55, 0.75, q.x - 0.25 * q.y)), rgb(tones[2])];
        for part in [BACK, wing, BACK_ON_TOP] {
            self.figure(at, size, 1.0, 1.9, part);
        }
    }

    fn evening(&mut self) {
        const SHORE: f32 = 0.56;
        let p = self.p;
        let (sky, sun) = (p.y < SHORE, p - Vec2::new(1.22, 0.475));
        let ripple = 0.010 * ((p.y - SHORE) * 90.0 + (p.x * 9.0).sin()).sin();
        let high = if sky { p.y + 0.03 * noise(p * 5.0) - 0.015 } else { SHORE - (p.y - SHORE) * 1.15 + ripple * 2.0 };
        self.c = ramp(&[(0.0, 0x6D73B0), (0.20, 0xB188BC), (0.38, 0xF3A096), (0.50, 0xFFC98B), (0.56, 0xFFE3A6)], high);
        if !sky {
            self.c *= Vec3::new(0.90, 0.90, 0.98);
        }
        // Long clouds, lit from below.
        for (x, y, w, h) in [(0.42, 0.17, 0.34, 0.026), (0.78, 0.23, 0.22, 0.018), (1.42, 0.13, 0.30, 0.028), (1.10, 0.30, 0.26, 0.014), (0.22, 0.33, 0.22, 0.014)] {
            let d = ellipse(p - Vec2::new(x, y + 0.012 * (p.x * 17.0 + x * 9.0).sin()), Vec2::new(w, h));
            self.soft(d, 0.022, 0x9C6FA0, 0.75);
            self.soft(d.max(y + 0.002 - p.y), 0.016, 0xFFB98A, 0.9);
        }
        self.soft(sun.length() - 0.12, 0.34, 0xFFE9A8, 0.75);
        if sky {
            self.fill(sun.length() - 0.075, 0xFFF6D2, 1.0);
            for (y, tone, seed) in [(0.475, 0xA77FA8, 0.0), (0.52, 0x7D6C99, 3.0)] {
                self.fill(y + 0.066 * (noise(Vec2::new(p.x * 3.2 + seed, seed)) - 0.5) - p.y, tone, 1.0);
            }
        } else {
            // The sun on the water: short strokes, the wider the nearer.
            let k = (p.y - SHORE) / (1.0 - SHORE);
            let row = (k * 13.0).floor();
            let wide = lerp(0.075, 0.02, k) + 0.07 * noise(Vec2::new(row, 7.0));
            let off = 0.05 * (noise(Vec2::new(row, 2.0)) - 0.5);
            self.fill(((k * 13.0).fract() - 0.5).abs() * 0.034 - 0.009 + ((sun.x - off).abs() - wide).max(0.0), 0xFFF0BC, 0.9);
        }
        // It sits on the shore and looks at it, its back to us. What it has lies on the ground.
        let bank = 0.90 - 0.10 * smooth(1.0, 0.0, p.x) + 0.02 * noise(p * Vec2::new(9.0, 1.0)) + 0.16 * smooth(0.95, 1.4, p.x);
        self.fill(bank - p.y, 0x4E4668, 1.0);
        self.reeds(0.03, 0.36, 0.93, 0.58, 10, 0x3F3A5C, 0.07);
        let q = p - Vec2::new(0.505, 0.845);
        let ball = self.draw(q, 1.0, BUNDLE);
        self.fill(ball, 0xF08E72, 0.8 * smooth(-0.02, 0.06, q.x));
        self.draw(q, 1.0, ITS_DOTS);
        self.back(Vec2::new(0.70, 0.80), 0.105, [0xD9B5C2, 0xFFF1D8, 0xB98A98], WING_DOWN);
    }

    fn turtle(&mut self) {
        let p = self.p;
        self.c = ramp(&[(0.0, 0xDDF0DC), (0.34, 0xB6DCC3), (0.60, 0x83BFAA), (1.0, 0x5C9C90)], p.y + 0.02 * noise(p * 6.0));
        // The other side of the pond, in the haze; its image in the water.
        self.soft(0.30 - 0.05 * noise(Vec2::new(p.x * 4.0, 1.0)) - p.y, 0.03, 0xA3CFB0, if p.y < 0.36 { 0.9 } else { 0.0 });
        self.reeds(1.36, 1.80, 0.40, 0.30, 11, 0x8FBE95, -0.04);
        self.gleams(&[(0.30, 0.45, 0.20), (1.30, 0.50, 0.24), (0.36, 0.92, 0.26), (1.44, 0.95, 0.22)], 0xDFF3E4);
        // Leaves on the water, a flower.
        for (x, y, r) in [(0.18, 0.70, 0.13), (1.62, 0.76, 0.15), (1.44, 0.63, 0.08)] {
            let q = p - Vec2::new(x, y);
            let cut = (q.x.atan2(q.y * 3.0) - 0.4).abs() < 0.16;
            if !cut {
                self.fill(ellipse(q, Vec2::new(r, r * 0.34)), 0x6BA45E, 1.0);
                self.fill(ellipse(q + Vec2::Y * 0.006, Vec2::new(r * 0.90, r * 0.27)), 0x82B96C, 1.0);
            }
        }
        self.lotus(Vec2::new(1.63, 0.745), 0.075);
        // Both on one stone.
        let stone = ellipse(p - Vec2::new(0.92, 0.86), Vec2::new(0.56, 0.12)) - 0.01 * noise(p * 8.0);
        self.soft(stone - 0.015, 0.05, 0x3F7C74, 0.7);
        self.fill(stone, 0x9AA5A0, 1.0);
        self.fill(stone.max(p.y - 0.80 - 0.02 * noise(p * 7.0)), 0xBCC6BE, 1.0);
        self.figure(Vec2::new(0.66, 0.70), 1.0, 1.0, 0.35, TURTLE);
        self.duck(Vec2::new(1.22, 0.665), 0.135, -1.0);
        // Nobody says a word.
        for k in 0..3 {
            self.fill((p - Vec2::new(0.90 + 0.050 * k as f32, 0.42)).length() - 0.011, 0xFFFFFF, 0.95);
        }
    }

    fn clouds(&mut self) {
        const SHORE: f32 = 0.78;
        let p = self.p;
        self.c = ramp(&[(0.0, 0x7DB9E2), (0.45, 0xA9D6EC), (0.78, 0xDDF1F2), (0.79, 0x9CCBD6), (1.0, 0x6CA9BE)], p.y);
        // The far shore.
        self.fill((SHORE - 0.035 - 0.02 * noise(Vec2::new(p.x * 5.0, 4.0)) - p.y).max(p.y - SHORE), 0x86B59A, 1.0);
        // Clouds hang so low that they nearly touch the water.
        for (x, y, k, a) in [(0.36, 0.22, 0.62, 0.7), (1.62, 0.16, 0.55, 0.7), (0.60, 0.53, 1.0, 1.0), (1.33, 0.535, 1.25, 1.0)] {
            let q = (p - Vec2::new(x, y)) / k;
            // Where a wing touches the last one, it gives a little.
            let dent = if k > 1.1 { 0.050 * (-((p - Vec2::new(1.105, 0.620)) / 0.070).length_squared()).exp() } else { 0.0 };
            let d = self.draw(q, 1.0, CLOUD).max(q.y - 0.075) * k + dent;
            let up = q + Vec2::new(0.045, 0.055);
            let shade = 0.85 * (0.5 + self.draw(up, 1.0, CLOUD).max(up.y - 0.03) * k / 0.09).clamp(0.0, 1.0);
            self.lay(d, 0.012, rgb(0xFFFFFF).lerp(rgb(0xBACFE8), shade), a);
        }
        if p.y > SHORE {
            // They stand on their heads in the water.
            let q = (Vec2::new(p.x, 2.0 * SHORE - p.y) - Vec2::new(1.30, 0.60)) / 1.22;
            let wave = 0.02 * ((p.y * 120.0).sin() + (p.x * 25.0).sin());
            let d = self.draw(q, 1.0, CLOUD).max(q.y - 0.2);
            self.soft(d + wave, 0.05, 0xE6F3F4, 0.55);
            self.fill(((p.y * 26.0).fract() - 0.5).abs() * 0.04 - 0.004 + ((p.x - 0.9 - 0.5 * (p.y * 40.0).sin()).abs() - 0.18).max(0.0), 0xEAF7F6, 0.7);
        }
        self.reeds(0.05, 0.42, 1.0, 0.52, 9, 0x6F9E62, 0.05);
        // It stands on the near shore, and touches one.
        self.fill(ellipse(p - Vec2::new(1.02, 1.05), Vec2::new(0.54, 0.145)) - 0.006 * noise(p * 30.0), 0x7DAE62, 1.0);
        self.fill(ellipse(p - Vec2::new(1.02, 1.075), Vec2::new(0.51, 0.145)), 0x93C172, 1.0);
        self.draw(p, 1.0, LEGS);
        self.back(Vec2::new(0.945, 0.762), 0.142, [0xEBE0CF, 0xFFFFFC, 0xBFA680], WING_UP);
    }

    /// A leaf for the mouse, as promised.
    fn leaf(&mut self) {
        const SHORE: f32 = 0.42;
        let (p, v) = (self.p, Vec2::new);
        self.c = ramp(&[(0.0, 0xF8D9D8), (0.24, 0xFDEBDD), (0.42, 0xFFF9E8), (0.43, 0xCDE8DA), (1.0, 0x86C0AE)], p.y + 0.015 * noise(p * 5.0));
        self.soft((SHORE - 0.03 - 0.06 * noise(v(p.x * 3.6, 5.0)) - p.y).max(p.y - SHORE), 0.02, 0xBCDCB9, 0.9);
        self.gleams(&[(0.92, 0.50, 0.17), (1.22, 0.57, 0.12), (0.72, 0.62, 0.12)], 0xF1FAF1);
        // Those that still stand hold their leaves up like umbrellas.
        for (x, y, r) in [(0.13, 0.36, 0.20), (0.44, 0.50, 0.12), (1.66, 0.45, 0.19), (1.40, 0.56, 0.09)] {
            self.fill(capsule(p, v(x, y), v(x + 0.02, 0.82), 0.0075), 0x76A768, 1.0);
            let q = p - v(x, y + 0.24 * r * ((p.x - x) / r).powi(2));
            self.fill(ellipse(q, v(r, r * 0.27)), 0x5C9D5B, 1.0);
            self.fill(ellipse(q + v(0.0, 0.055 * r), v(r * 0.94, r * 0.20)), 0x82BE70, 1.0);
        }
        self.fill(capsule(p, v(0.31, 0.26), v(0.33, 0.80), 0.0065), 0x76A768, 1.0);
        self.lotus(v(0.31, 0.27), 0.125);
        let bank = 0.80 - 0.04 * smooth(0.4, 1.5, p.x) + 0.012 * noise(p * v(10.0, 2.0));
        self.fill(bank - p.y, 0xBFD58C, 1.0);
        self.soft(bank + 0.07 - p.y, 0.09, 0xA6C173, 1.0);
        // The one on the ground, its veins like the spokes of a wheel.
        let q = (p - v(1.19, 0.835)) / v(0.47, 0.118);
        let (a, r) = (q.y.atan2(q.x), q.length());
        let d = (r - 1.0 - 0.016 * (a * 9.0 + 0.6).sin()) * 0.118;
        self.soft(d - 0.012, 0.05, 0x6C8C4C, 0.6);
        self.fill(d, 0x4F9A55, 1.0);
        self.fill(d + 0.010, 0x76BB66, 1.0);
        self.soft(d + 0.055, 0.06, 0x8ECD76, 0.9);
        let spoke = a / TAU * 14.0;
        self.fill(((spoke - spoke.round()).abs() * TAU / 14.0 * r * 0.25 - 0.0035).max(d + 0.018), 0xC0E8A0, 0.9);
        self.fill(ellipse(p - v(1.19, 0.835), v(0.030, 0.010)), 0xD8F2BC, 1.0);
        // Dew.
        for (x, y, r) in [(0.96, 0.868, 0.018), (1.02, 0.795, 0.012), (1.50, 0.862, 0.016)] {
            for (dx, dy, w, h, tone, a) in [(0.0, 0.004, 1.0, 0.62, 0x55A050, 0.8), (0.0, 0.0, 1.0, 0.62, 0xDDF5E2, 0.95), (-r * 0.3, -r * 0.2, 0.35, 0.2, 0xFFFFFF, 1.0)] {
                self.fill(ellipse(p - v(x + dx, y + dy), v(w, h) * r), tone, a);
            }
        }
        self.figure(v(1.27, 0.765), 1.0, 1.0, 0.25, MOUSE);
        self.duck(v(0.54, 0.725), 0.165, 1.0);
    }

    /// By the fire of its aunt. There are three herbs in the soup, and one it knows.
    fn soup(&mut self) {
        let (p, v) = (self.p, Vec2::new);
        self.c = ramp(&[(0.0, 0x333A63), (0.42, 0x574D78), (0.70, 0x87637A), (0.71, 0x65505E), (1.0, 0x4A3C4E)], p.y + 0.02 * noise(p * 4.0));
        for k in 0..11 {
            let at = v(0.56 + (k as f32 * 0.618).fract() * 1.24, 0.04 + 0.34 * (k as f32 * 0.383).fract());
            self.fill((p - at).length() - 0.0055, 0xFFF3CF, 0.8);
        }
        self.reeds(1.50, 1.80, 0.75, 0.46, 9, 0x40405F, -0.05);
        // The fire, and all that is warm around it.
        self.soft((p - v(0.90, 0.84)).length() - 0.12, 0.95, 0xFFA04A, 0.62);
        self.draw(p, 1.0, LOGS);
        for (x, high, wide) in [(0.79, 0.13, 0.050), (1.00, 0.14, 0.050), (0.90, 0.18, 0.066)] {
            for (k, tone) in [(1.0, 0xFF8A3A), (0.62, 0xFFD15C)] {
                let t = ((0.945 - p.y) / (high * k)).clamp(0.0, 1.0);
                let half = wide * k * (1.0 - t) * (t * 2.2 + 0.35).sqrt();
                self.fill(((p.x - x - 0.018 * t * (t * 5.0 + x * 9.0).sin()).abs() - half).max(p.y - 0.945).max(0.945 - high * k - p.y), tone, 1.0);
            }
        }
        self.draw(p - v(0.90, 0.61), 1.0, POT);
        self.draw(p, 1.0, HERBS);
        for k in 0..6 {
            let at = v(1.045, 0.52).lerp(v(1.085, 0.30), 0.34 + 0.13 * k as f32);
            for s in [-1.0, 1.0] {
                self.fill(capsule(p, at, at + v(s * (0.052 - 0.006 * k as f32), -0.030), 0.0052), 0x7CC3A0, 1.0);
            }
        }
        self.asks(v(0.725, 0.185), 0.075);
        self.asks(v(1.105, 0.175), 0.075);
        if p.x < 0.80 {
            self.aunt();
        }
        // The duck has got a bowl, and looks into the pot.
        self.duck(v(1.44, 0.70), 0.165, -1.0);
        self.draw(p - v(1.215, 0.845), 1.0, BOWL);
        for x in [0.82, 1.00] {
            let off = p.x - x - 0.035 * (p.y * 13.0 + x * 7.0).sin();
            self.soft(off.abs() - 0.012, 0.07, 0xFFFFFF, 0.30 * smooth(0.50, 0.40, p.y) * smooth(0.0, 0.22, p.y));
        }
    }
    fn aunt(&mut self) {
        let p = self.p;
        let white = self.draw(p, 1.0, AUNT);
        // Dusk behind her, the fire before her.
        self.fill(white, 0xCDB6C6, 0.75 * smooth(0.17, -0.02, p.x + 0.25 * (p.y - 0.7)));
        self.fill(white, 0xFFD7A6, 0.75 * smooth(0.20, 0.40, p.x) * smooth(0.45, 0.80, p.y));
        let cloth = self.draw(p, 1.0, HER_HEAD);
        let dots = Vec2::new(p.x + 0.35 * p.y, p.y - 0.35 * p.x) * 20.0;
        let dots = ((dots - dots.floor()) - 0.5).length() / 20.0 - 0.0075;
        self.fill(dots.max(cloth + 0.007), 0xFFFFFF, 0.95);
        let wing = self.draw(p, 1.0, HER_WING);
        self.fill(wing, 0xFFD7A6, 0.55 * smooth(0.50, 0.75, p.y));
        self.draw(p, 1.0, ITS_FEATHERS);
    }

    /// With a leaf on its head it is nearly one of them. They do not know it; it has said hello.
    fn ducks(&mut self) {
        const SHORE: f32 = 0.42;
        let (p, v) = (self.p, Vec2::new);
        self.c = ramp(&[(0.0, 0xFFFAE8), (0.28, 0xFFEFC8), (0.42, 0xFBDD9C), (0.43, 0xDDE6C8), (0.70, 0xA6CDBD), (1.0, 0x70ADA5)], p.y + 0.02 * noise(p * 5.0));
        // Reeds in autumn, tuft beside tuft, and their gold in the water.
        for (up, seed, tone, deep) in [(0.115, 2.0, 0xEFCB7C, 0xDDAF58), (0.060, 6.0, 0xD9A951, 0xB98435)] {
            let high = up * (0.45 + 0.75 * noise(v(p.x * 7.0, seed))) + 0.034 * noise(v(p.x * 58.0, seed + 1.0));
            let d = (SHORE - high - p.y).max(p.y - SHORE);
            self.fill(d, tone, 0.95);
            self.fill(d, deep, 0.7 * noise(v(p.x * 74.0, p.y * 5.0 + seed)) * smooth(SHORE - high, SHORE, p.y));
            self.soft((p.y - SHORE - high * 1.1 - 0.010 * (p.y * 160.0).sin()).max(SHORE - p.y), 0.05, tone, 0.35);
        }
        for k in 0..5 {
            // Some fly already.
            let at = v(0.60 + 0.065 * k as f32, 0.17 - 0.030 * (2.0 - (k as f32 - 1.0).abs()));
            for x in [-0.020, 0.020] {
                self.fill(capsule(p, at, at + v(x, -0.010 - 0.004 * (k % 2) as f32), 0.0032), 0xB08A5E, 0.85);
            }
        }
        self.gleams(&[(0.36, 0.86, 0.20), (0.92, 0.80, 0.16), (1.24, 0.92, 0.22), (0.62, 0.95, 0.13)], 0xEAF5EA);
        self.reeds(0.02, 0.17, 1.0, 0.60, 6, 0xB98B3C, 0.05);
        for at in [v(0.33, 0.630), v(0.655, 0.545), v(0.985, 0.640)] {
            const SIZE: f32 = 0.118;
            self.soft(ellipse((p - at) / SIZE - v(-0.05, 0.52), v(0.70, 0.18)) * SIZE, 0.05, 0x7A6A50, 0.35);
            // The water hides the rest of it.
            if p.y < at.y + 0.34 * SIZE {
                self.figure(at, SIZE, -1.0, 1.5, MALLARD);
            }
            self.fill(ellipse((p - at) / SIZE - v(0.0, 0.35), v(1.20, 0.050)) * SIZE, 0xF1F8EC, 0.85);
        }
        // The water hides its legs.
        const SIZE: f32 = 0.170;
        let at = v(1.42, 0.615);
        let q = (p - at) * v(-1.0, 1.0) / SIZE;
        if q.y < 0.62 {
            self.draw(q, SIZE, WAVES);
            self.duck(at, SIZE, -1.0);
            // Its leaf, as green as their heads.
            let leaf = ellipse(q - v(0.18, -0.66), v(0.70, 0.34)).max(q.y + 0.60 - 0.05 * (q.x * 9.0).cos() + 0.10 * q.x);
            self.fill((leaf - 0.03) * SIZE, 0x2D7550, 1.0);
            self.fill(leaf * SIZE, 0x3F9B68, 1.0);
            self.draw(q, SIZE, STEM);
        }
        self.draw(q, SIZE, AFLOAT);
    }

    fn rain(&mut self) {
        const SHORE: f32 = 0.50;
        let (p, v) = (self.p, Vec2::new);
        self.c = ramp(&[(0.0, 0x7F95A5), (0.44, 0xB8C8CC), (0.50, 0xC6D3D2), (0.51, 0x8FA9AE), (1.0, 0x64868F)], p.y + 0.03 * noise(p * v(3.0, 7.0)));
        self.soft((SHORE - 0.045 - 0.05 * noise(v(p.x * 3.4, 9.0)) - p.y).max(p.y - SHORE), 0.02, 0x8AA3A0, 0.9);
        self.reeds(1.42, 1.80, 0.62, 0.40, 10, 0x6D8F78, -0.05);
        // Rings where drops have fallen.
        for k in 0..15 {
            let at = v((k as f32 * 0.417).fract() * 1.82, 0.57 + 0.41 * (k as f32 * 0.618).fract());
            let r = lerp(0.035, 0.105, (k as f32 * 0.37).fract()) * lerp(0.5, 1.2, (at.y - 0.55) / 0.45);
            let far = ((p - at) * v(1.0, 3.0)).length();
            self.fill(((far - r).abs() - 0.006).max(-0.004), 0xD9E8EA, 0.75);
            self.fill(((far - r * 0.45).abs() - 0.004).max(-0.003), 0xD9E8EA, 0.6);
        }
        // Under a leaf it is dry.
        let q = p - v(0.86, 0.36);
        let wave = (q.x * 8.0).cos();
        let leaf = ellipse(q - v(0.0, 0.030 * wave), v(0.36, 0.115));
        let dry = p.y > 0.36 && q.x.abs() < 0.30 + 0.05 * p.y;
        if !dry {
            // It falls aslant.
            let s = v(p.x + p.y * 0.22, p.y);
            for (n, a) in [(15.0, 0.55), (26.0, 0.32)] {
                let col = (s.x * n).floor();
                let y = (s.y * 2.3 + noise(v(col * 3.1, n)) * 7.0).fract();
                self.fill((((s.x * n).fract() - 0.5).abs() / n - 0.0022).max((y - 0.5).abs() / 2.3 - 0.075), 0xEEF6F7, a);
            }
        }
        self.draw(p, 1.0, ISLAND);
        self.duck(v(0.80, 0.755), 0.135, 1.0);
        self.fill(leaf, 0x5E9A55, 1.0);
        self.fill(ellipse(q - v(0.0, 0.022 * wave - 0.016), v(0.335, 0.082)).max(leaf), 0x7DB565, 1.0);
        for k in -3..=3 {
            self.fill(capsule(q, v(0.0, -0.005), v(0.105 * k as f32, 0.050 + 0.030 * (0.84 * k as f32).cos() - 0.018 * (k as f32).abs()), 0.0032).max(leaf + 0.01), 0xA6D184, 0.9);
        }
        // Drops run off its edge.
        for (x, y) in [(0.505, 0.47), (0.52, 0.60), (1.215, 0.50), (1.20, 0.68), (0.86, 0.500)] {
            self.fill(ellipse(p - v(x, y), v(0.009, 0.015)), 0xF2FAFB, 0.95);
        }
    }
}

pub fn paint(what: Picture, w: usize, h: usize) -> Vec<Px> {
    let px = 1.0 / h as f32;
    (0..w * h).map(|i| {
        let mut b = Brush { p: Vec2::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) * px, px: px * 1.1, c: Vec3::ZERO, own: [Vec3::ZERO; 2] };
        match what {
            Picture::Evening => b.evening(),
            Picture::Turtle => b.turtle(),
            Picture::Clouds => b.clouds(),
            Picture::Rain => b.rain(),
            Picture::Leaf => b.leaf(),
            Picture::Soup => b.soup(),
            Picture::Ducks => b.ducks(),
        }
        // The grain of the paper.
        let c = (b.c * (0.985 + 0.03 * noise(b.p * 95.0))).clamp(Vec3::ZERO, Vec3::splat(255.0));
        [c.x as u8, c.y as u8, c.z as u8, 255]
    }).collect()
}
