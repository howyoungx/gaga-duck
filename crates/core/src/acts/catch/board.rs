//! The board with the result, as the duck holds it up when a game is over: it has sat down on it, more or less, and is so
//! full that it takes two pulls. What it looks like is the same as in the rope game (hud.rs).
use crate::hud::Raised;
use crate::util::{lerp, part, smooth};
use glam::Vec2;

/// The middle of the board is so far above its head, and it comes from so far below that.
const UP: f32 = 0.66;
const DEEP: f32 = 1.45;

/// Over the duck at `x`, whose head is so high: `t` seconds after the board came. `burp`: since when it burps, which gives the
/// board a push.
pub fn raised(x: f32, head: f32, t: f32, burp: f32) -> Raised {
    // A pull; nothing doing; and one more.
    let up = 0.45 * smooth(0.0, 0.14, t) + 0.55 * smooth(0.24, 0.40, t);
    let shake = |t: f32, much: f32| if t < 0.0 { 0.0 } else { much * (t * 19.0).sin() * (-t * 6.0).exp() };
    Raised {
        at: Vec2::new(x, lerp(head + UP - DEEP, head + UP, up) + shake(burp, 0.09)),
        lean: 0.14 * smooth(0.42, 0.20, t) * part(0.0, 0.1, t) + shake(t - 0.36, 0.12) - shake(burp - 0.04, 0.10),
        size: 0.6 + 0.4 * smooth(0.0, 0.1, t),
        hands: None,
    }
}
