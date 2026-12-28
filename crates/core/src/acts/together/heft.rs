//! How heavy a thing is. Nobody believes a face: people see it from what moves first. Something light goes up together with the wing.
//! Something heavy stays where it is while the duck goes down and blows itself up, then it gets stuck half way and trembles, and when
//! it comes down it shakes the duck off its feet. So whatever is lifted here goes by one of these three rules, and what is light never trembles.
use crate::util::{bump, hold, part, smooth};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heft {
    /// A book, a pen, a pair of glasses.
    Light,
    /// A dumbbell, a rubber band, a basin full of water.
    Middle,
    /// A barbell, a rope that somebody pulls at; and its own belly, when it wants to sit up.
    Heavy,
}

/// One moment of a lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    /// How far up the thing is: 0 where it was, 1 where it is to go.
    pub up: f32,
    /// `pose.squash *= squash`: it goes down before the thing comes up.
    pub squash: f32,
    /// To be added to where the thing is, and the wings on it (duck units): it trembles.
    pub shake: f32,
    /// `pose.at.y += hop`: something heavy has come down beside it.
    pub hop: f32,
}

struct Rule {
    /// How far it goes down first, and how much later than the duck the thing moves.
    low: f32,
    late: f32,
    /// Seconds on the way up; so many of them it is stuck half way; and so long it trembles at the top.
    rise: f32,
    stuck: f32,
    top: f32,
    /// Seconds on the way down, how low the duck goes with it, and how high it is thrown.
    fall: f32,
    lands: f32,
    hop: f32,
}

/// It trembles ten times a second, by so much either way.
const OFTEN: f32 = 10.0;
const WIDE: f32 = 0.015;

impl Heft {
    fn rule(self) -> Rule {
        match self {
            Heft::Light => Rule { low: 0.98, late: 0.0, rise: 0.25, stuck: 0.0, top: 0.0, fall: 0.20, lands: 1.0, hop: 0.0 },
            Heft::Middle => Rule { low: 0.92, late: 0.12, rise: 0.60, stuck: 0.0, top: 0.30, fall: 0.25, lands: 0.95, hop: 0.0 },
            Heft::Heavy => Rule { low: 0.84, late: 0.35, rise: 1.60, stuck: 0.5, top: 0.0, fall: 0.15, lands: 0.90, hop: 0.06 },
        }
    }
    /// Seconds from the beginning until it is up, and from the top until it lies there.
    pub fn rises(self) -> f32 {
        let r = self.rule();
        r.late + r.rise
    }
    pub fn falls(self) -> f32 {
        self.rule().fall
    }
    /// So many seconds after it has begun to lift it. (Before that, and afterwards, too: then it holds it up.)
    pub fn lift(self, t: f32) -> Lift {
        let r = self.rule();
        let (half, from) = (0.5 * (r.rise - r.stuck), r.late);
        let up = if r.stuck > 0.0 {
            0.5 * smooth(from, from + half, t) + 0.5 * smooth(from + half + r.stuck, from + r.rise, t)
        } else {
            smooth(from, from + r.rise, t)
        };
        // Down before anything moves, and up again with it, a little higher than it was.
        let down = smooth(0.0, (0.9 * r.late).max(0.10), t) * (1.0 - smooth(from, from + 0.7 * r.rise, t));
        let grows = 0.35 * (1.0 - r.low) * hold(t - from - 0.6 * r.rise, 0.4 * r.rise + 0.25, 0.15, 0.25);
        let stuck = hold(t - from - half + 0.05, r.stuck + 0.10, 0.08, 0.12) * if r.stuck > 0.0 { 1.0 } else { 0.0 };
        let top = hold(t - from - r.rise, r.top, 0.05, 0.12) * if r.top > 0.0 { 1.0 } else { 0.0 };
        Lift { up, squash: 1.0 - (1.0 - r.low) * down + grows, shake: WIDE * stuck.max(0.6 * top) * (t * OFTEN * TAU).sin(), hop: 0.0 }
    }
    /// So many seconds after it has let it go down again.
    pub fn lower(self, t: f32) -> Lift {
        let r = self.rule();
        let x = part(0.0, r.fall, t);
        let after = t - r.fall;
        Lift { up: 1.0 - x * x, squash: 1.0 - (1.0 - r.lands) * hold(after, 0.22, 0.05, 0.17), shake: 0.0, hop: r.hop * bump(part(0.0, 0.20, after)).max(0.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Heft; 3] = [Heft::Light, Heft::Middle, Heft::Heavy];
    fn steps(secs: f32) -> impl Iterator<Item = f32> {
        (0..=(secs * 60.0) as usize).map(|i| i as f32 / 60.0)
    }

    #[test]
    fn it_goes_up_and_down_without_a_jerk() {
        for h in ALL {
            for (what, f, from, to, secs) in [("up", Heft::lift as fn(Heft, f32) -> Lift, 0.0, 1.0, h.rises()), ("down", Heft::lower, 1.0, 0.0, h.falls())] {
                let mut was = f(h, 0.0);
                assert_eq!((was.up, was.squash, was.hop), (from, 1.0, 0.0), "{h:?} {what}");
                for t in steps(secs + 1.5) {
                    let now = f(h, t);
                    assert!((now.up - was.up) * (to - from) >= -1e-6 && (now.up - was.up).abs() < 0.25, "{h:?} {what} at {t}");
                    assert!((now.squash - was.squash).abs() < 0.05 && now.shake.abs() <= WIDE && now.hop >= 0.0, "{h:?} {what} at {t}: {now:?}");
                    was = now;
                }
                assert_eq!((was.up, was.squash, was.shake, was.hop), (to, 1.0, 0.0, 0.0), "{h:?} {what}");
            }
        }
    }

    /// The heavier it is the later it moves, the further the duck goes down for it, and the longer it takes; and only what is heavy
    /// gets stuck on its way.
    #[test]
    fn people_can_see_what_is_heavy() {
        let begins = |h: Heft| steps(3.0).find(|t| h.lift(*t).up > 0.02).unwrap();
        let low = |h: Heft| steps(3.0).map(|t| h.lift(t).squash).fold(1.0, f32::min);
        for w in ALL.windows(2) {
            assert!(begins(w[0]) < begins(w[1]) && low(w[0]) > low(w[1]) + 0.04 && w[0].rises() < w[1].rises(), "{w:?}");
        }
        assert!(low(Heft::Heavy) < 0.86 && Heft::Heavy.lift(0.3).up == 0.0);
        let trembles = |h: Heft| steps(h.rises()).any(|t| h.lift(t).shake.abs() > 0.5 * WIDE);
        assert!(trembles(Heft::Heavy) && !trembles(Heft::Middle) && !trembles(Heft::Light));
        assert!(!steps(9.0).any(|t| Heft::Light.lift(t).shake != 0.0));
        assert!(steps(1.0).any(|t| Heft::Heavy.lower(t).hop > 0.05));
    }
}
