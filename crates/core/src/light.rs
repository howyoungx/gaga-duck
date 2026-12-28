//! The studio light, painted once onto a ball: later a spot is lit by looking up where it faces.
//!
//! No measured lamps but a painter's recipe: a row of colours from the shade to the window. White things live or die
//! by the colour of their shade, so that is chosen by hand and never grows grey; and nothing can burn out.
use crate::raster::{hex, same_bits};
use crate::util::smooth;
use glam::Vec3;
use wide::{f32x4, i16x8, i32x4};

/// Towards the big window at the upper left.
pub const WINDOW: Vec3 = Vec3::new(-0.46, 0.66, 0.594);
/// Where the table under it throws light back from.
const TABLE: Vec3 = Vec3::new(0.30, -0.82, 0.487);

/// How one kind of surface answers the light. Colours are what a purely white thing shows on the screen.
pub struct Recipe {
    /// From facing away from the window to facing it, in even steps.
    pub steps: [u32; 7],
    /// The light from below, and how much of it.
    pub bounce: (u32, f32),
    /// Seen edge-on the colour deepens, as if drawn around with a soft pencil: keeps white visible on white.
    /// On the bright side, on the dark side, and how far in it reaches.
    pub edge: (u32, u32, f32),
    /// The shine: how strong, and how wide, in radians.
    pub shine: (f32, f32),
}

/// Plumage and cloth: matt, apricot in the shade, a peach glow where light turns into it.
pub const SOFT: Recipe = Recipe {
    steps: [0xDFA98C, 0xEEC0A2, 0xF9D8C0, 0xFFEAD8, 0xFFF7EE, 0xFFFEFB, 0xFFFFFF],
    bounce: (0xFFE0CC, 0.55),
    edge: (0xEEC6A6, 0xDCA384, 0.41),
    shine: (0.0, 0.5),
};

/// The duck's own plumage: less peach in its shade, but a wider rim of it. The line around it comes out of that, as if the
/// skin itself grew darker there. See `Ball::plume`.
pub const PLUME: Recipe = Recipe {
    steps: [0xDDAF95, 0xEDC6AB, 0xF8DCC7, 0xFEEDDF, 0xFFF8F0, 0xFFFEFB, 0xFFFFFF],
    bounce: (0xFDE3D2, 0.50),
    edge: (0xEFC8AA, 0xDEA688, 0.485),
    shine: SOFT.shine,
};

/// Beaks and feet, wood: a wide, silky shine.
pub const SATIN: Recipe = Recipe {
    steps: [0xC98D78, 0xDDA68E, 0xEFC4AB, 0xFBE2CC, 0xFFF6E8, 0xFFFFFA, 0xFFFFFF],
    bounce: (0xFFD9B8, 0.45),
    edge: (0xEBC4A4, 0xC98F72, 0.30),
    shine: (0.26, 0.34),
};

/// Glass and glaze.
pub const GLOSSY: Recipe = Recipe {
    steps: [0xC79A88, 0xDCB5A0, 0xEFD0BB, 0xFAE6D6, 0xFFF6EC, 0xFFFFFC, 0xFFFFFF],
    bounce: (0xFFE2CC, 0.45),
    edge: (0xE8CBB2, 0xC59A80, 0.40),
    shine: (0.90, 0.13),
};

/// The outline, drawn with a pencil of apricot brown: on the side away from the light, and in it. Then that of beak and feet.
pub const LINE: [[u32; 2]; 2] = [[0xC48A5C, 0xD09A68], [0xC25E1E, 0xDE8632]];

/// How wide it is in pixels, for so many of them to a duck unit: about one at the usual size.
pub fn pen(unit: f32) -> f32 {
    (unit * 0.0100).max(0.9)
}

/// How much of the light there is on it (0 to 1) where it runs around something that ends there to the right (x) and
/// above (y); and how wide it is there: finer underneath.
pub fn line(x: f32, y: f32) -> (f32, f32) {
    let lit = smooth(-0.7, 0.9, y * 0.82 - x * 0.57);
    (lit, 1.00 - 0.25 * smooth(0.50, 0.95, -y))
}

/// How much of the light is lost in a hollow that a fingertip presses into soft flesh; below 0 there is more of it. `far`: how
/// far a spot is from the middle, squared, 1 where the hollow ends; `side`: how far towards the window, -1 to 1; `much`: how
/// deep it is, 1 as deep as a finger gets, and below 0 the flesh stands out there instead.
pub fn hollow(far: f32, side: f32, much: f32) -> f32 {
    let left = 1.0 - far;
    // The wall on the side of the window looks away from it, the one across towards it. What wells up around the finger does
    // it the other way round.
    let wall = side * left * (1.7 - 2.75 * far);
    // It is darkest under the finger, and there is a bright ring around. What stands out has only its walls to show itself by.
    let bed = left * left * (0.62 - 1.20 * smooth(0.24, 0.62, far));
    much * if much > 0.0 { wall + bed } else { 1.2 * wall }
}

pub const SIZE: usize = 128;
/// The table's rows, and what is read beside the last spot.
const ROOM: usize = SIZE * (SIZE + 1) + 2;
/// Light 1 in the table. It reaches up to 8: far more than white, even in a dark room.
const UNIT: f32 = 4096.0;

/// Red, green, blue of the light that soaks in; and how much shines off the surface.
#[derive(Clone)]
pub struct Ball {
    /// Small numbers, so that a ball fits into the fast memory of a processor. Its size is fixed: then no spot that
    /// `look` can come up with lies outside, and it need not check.
    tex: Box<[[i16; 4]; ROOM]>,
}

/// From screen values to linear light.
fn linear(c: Vec3) -> Vec3 {
    let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    Vec3::new(f(c.x), f(c.y), f(c.z))
}

fn screen(c: u32) -> Vec3 {
    let l = hex(c);
    let f = |v: f32| if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    Vec3::new(f(l.x), f(l.y), f(l.z))
}

/// A soft curve through all the steps; `x` 0 to 1.
fn ramp(steps: &[Vec3], x: f32) -> Vec3 {
    let last = steps.len() - 1;
    let x = x.clamp(0.0, 1.0) * last as f32;
    let i = (x as usize).min(last - 1);
    let t = x - i as f32;
    let at = |k: isize| steps[k.clamp(0, last as isize) as usize];
    let (a, b, c, d) = (at(i as isize - 1), at(i as isize), at(i as isize + 1), at(i as isize + 2));
    (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5
}

impl Ball {
    pub fn paint(r: &Recipe) -> Self {
        Self::lit(r, WINDOW, TABLE)
    }

    /// The duck's own plumage. Its rim hardly deepens any more towards its very end: there it would glow like plastic.
    pub fn plume() -> Self {
        Self::rimmed(&PLUME, WINDOW, TABLE, 0.46)
    }

    /// The same for a room that is lit from elsewhere: by a bedside lamp, say. `table`: where light is thrown back from.
    pub fn lit(r: &Recipe, window: Vec3, table: Vec3) -> Self {
        Self::rimmed(r, window, table, 1.0)
    }

    /// `most`: how much of its edge there is where a surface is seen edge-on.
    fn rimmed(r: &Recipe, window: Vec3, table: Vec3, most: f32) -> Self {
        let steps = r.steps.map(screen);
        let (window, table) = (window.normalize(), table.normalize());
        let half = (window + Vec3::Z).normalize();
        let mut tex = vec![[0.0; 4]; SIZE * SIZE];
        for (i, t) in tex.iter_mut().enumerate() {
            let x = (i % SIZE) as f32 / (SIZE - 1) as f32 * 2.0 - 1.0;
            let y = (i / SIZE) as f32 / (SIZE - 1) as f32 * 2.0 - 1.0;
            let r2 = x * x + y * y;
            let n = if r2 >= 0.9995 { Vec3::new(x, y, 0.022 * r2.sqrt()) } else { Vec3::new(x, y, (1.0 - r2).sqrt()) }.normalize();
            let lit = n.dot(window) * 0.5 + 0.5;
            let mut c = ramp(&steps, lit);
            let up = n.dot(table).max(0.0);
            c = c.lerp(screen(r.bounce.0), r.bounce.1 * up * up * (1.0 - smooth(0.35, 0.75, lit)));
            let rim = smooth(r.edge.2, 0.0, n.z);
            let rim = rim * (1.0 - (1.0 - most) * rim);
            c = c.lerp(screen(r.edge.1).lerp(screen(r.edge.0), smooth(0.25, 0.80, lit)), rim);
            let c = linear(c);
            let off = n.dot(half).clamp(-1.0, 1.0).acos() / r.shine.1;
            *t = [c.x, c.y, c.z, r.shine.0 * (-off * off).exp() * (1.0 - rim)];
        }
        tex.resize(ROOM, [0.0; 4]);
        let tex: Vec<_> = tex.into_iter().map(|t| t.map(|v| (v * UNIT).round() as i16)).collect();
        Ball { tex: tex.try_into().unwrap() }
    }

    /// The light between two others: `k` of the way from this one to `o`. For lamps that are turned up and down.
    pub fn mix(&self, o: &Ball, k: f32) -> Ball {
        let k = (k.clamp(0.0, 1.0) * 256.0) as i32;
        let mut tex = self.tex.clone();
        for (a, b) in tex.iter_mut().zip(o.tex.iter()) {
            *a = std::array::from_fn(|i| (a[i] as i32 + ((b[i] as i32 - a[i] as i32) * k >> 8)) as i16);
        }
        Ball { tex }
    }

    /// The light on four spots at once, each on a ball of its own. `n`: where they face (z: to the viewer); it may have
    /// any length.
    #[inline(always)]
    pub fn look(balls: [&Ball; 4], n: [[f32; 4]; 4]) -> [f32x4; 4] {
        const HALF: f32 = (SIZE - 1) as f32 * 0.5;
        const LAST: f32 = (SIZE - 1) as f32 - 0.001;
        /// All four neighbours together weigh so much.
        const ONE: i32 = 1 << 14;
        let splat = f32x4::splat;
        let [x, y, z, _] = f32x4::transpose(n.map(f32x4::from));
        let k = splat(HALF) / (x * x + y * y + z * z).fast_max(splat(1e-12)).sqrt();
        let place = |v: f32x4| {
            let v = (v * k + splat(HALF)).fast_max(f32x4::ZERO).fast_min(splat(LAST));
            let whole = v.fast_trunc_int();
            (whole, (v - whole.round_float()) * splat(ONE as f32))
        };
        let ((i, u), (j, v)) = (place(x), place(y));
        let at = (j * i32x4::splat(SIZE as i32) + i).to_array();
        // What each neighbour weighs; then those side by side as a pair of small numbers in a large one.
        let both = u * v * splat(1.0 / ONE as f32);
        let [b, c, d] = [u - both, v - both, both].map(|w| w.fast_trunc_int());
        let (upper, lower) = ((i32x4::splat(ONE) - b - c - d + (b << 16i32)).to_array(), (c + (d << 16i32)).to_array());
        std::array::from_fn(|s| {
            let t = &balls[s].tex;
            let k = at[s] as usize % (SIZE * SIZE);
            let row = |k: usize, w: i32| pair([t[k], t[k + 1]]).dot(same_bits(i32x4::splat(w)));
            (row(k, upper[s]) + row(k + SIZE, lower[s])).round_float() * splat(1.0 / (UNIT * ONE as f32))
        })
    }
}

/// Puts the numbers of two neighbours side by side: both reds, both greens, both blues, both shines. Said in the words of
/// each processor, for the compiler does not find them by itself: it would fetch every number on its own.
#[inline(always)]
fn pair(two: [[i16; 4]; 2]) -> i16x8 {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: every such processor has SSE2.
    return unsafe {
        use std::arch::x86_64::*;
        let v = same_bits(two);
        same_bits(_mm_unpacklo_epi16(v, _mm_srli_si128::<8>(v)))
    };
    #[cfg(target_arch = "aarch64")]
    // SAFETY: every such processor has NEON.
    return unsafe {
        use std::arch::aarch64::*;
        let v: int16x8_t = same_bits(two);
        same_bits(vzip1q_s16(v, vextq_s16::<4>(v, v)))
    };
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return {
        let v = same_bits(two);
        same_bits(std::arch::wasm32::i16x8_shuffle::<0, 4, 1, 5, 2, 6, 3, 7>(v, v))
    };
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", all(target_arch = "wasm32", target_feature = "simd128"))))]
    i16x8::from(std::array::from_fn::<i16, 8, _>(|i| two[i % 2][i / 2]))
}
