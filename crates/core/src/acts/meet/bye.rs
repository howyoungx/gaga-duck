//! Goodbye: short and in good spirits. Whoever wants to go is not kept: within a second there is nothing left, neither the duck
//! nor its last words, which are few enough to be read in that time.
use super::{may_talk, wave, wear, Act, Ctx, Flow, Hello, Room, TOP};
use crate::acts::keys::{k, osc};
use crate::fx::Bit;
use crate::lines::Say;
use crate::mien;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::synth::Sound;
use crate::util::{hold, part, smooth};
use glam::vec2;

/// Seconds until its last words fade, and it has left. (The fading takes 0.2 s, see crates/win/src/app.rs, and Windows needs a
/// moment for its menu: together less than a second.)
const ALL: f32 = 0.72;

pub struct Bye {
    /// What happens when it has waved.
    then: Ask,
    side: f32,
    /// So much higher hang its last words.
    high: f32,
    /// Seconds since it has gone; since it has asked for what comes then; how many of these somebody could have seen that
    /// it is not there.
    gone: Option<f32>,
    asked: Option<f32>,
    missed: f32,
}

impl Bye {
    pub fn new(then: Ask) -> Self {
        Bye { then, side: 0.0, high: 0.0, gone: None, asked: None, missed: 0.0 }
    }
    /// Seconds until it is gone.
    fn len(&self) -> f32 {
        if self.then == Ask::Quit { 0.60 } else { 0.66 }
    }
}

impl Act for Bye {
    fn name(&self) -> &'static str {
        "bye"
    }
    /// A finger in the way does not keep it.
    fn firm(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        self.asked.is_none()
    }
    fn shows_duck(&self) -> bool {
        self.gone.is_none()
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 1.9, right: 1.9, ..Room::default() }
    }
    /// Its words stay where they are while it shrinks below them.
    fn crown(&self, _p: &Pose) -> f32 {
        TOP + self.high
    }

    fn step(&mut self, c: &mut Ctx) -> Flow {
        let len = self.len();
        if let Some(t) = &mut self.gone {
            *t += c.dt;
            c.pose.size = 0.0;
            let Some(since) = &mut self.asked else {
                // (The window around them fades just as fast as a bubble does.)
                if *t >= ALL - len || c.bubble.words().is_none() {
                    c.bubble.hush();
                    c.asks.push(self.then);
                    self.asked = Some(0.0);
                }
                return Flow::Stay;
            };
            *since += c.dt;
            // Shown again, by whatever way, or not taken away after all: there must always be a duck.
            if !c.hidden {
                self.missed += c.dt;
            }
            let was_hidden = *since - self.missed > 0.05;
            let patience = if self.then == Ask::Quit { 2.5 } else { 0.6 };
            if !c.hidden && was_hidden || self.missed > patience {
                return Flow::Then(Box::new(Hello::again(0.0)));
            }
            return Flow::Stay;
        }
        if self.side == 0.0 {
            self.side = c.rng.sign();
            // What it was just saying does not hold anybody up.
            c.bubble.cut();
            if may_talk(c) {
                if self.then == Ask::Quit {
                    c.tell(Say::Bye);
                } else {
                    // (On a phone, and on a page that is not much wider, the button that brings it back is not in that corner.)
                    crate::lines::tell_hiding(c.means != Means::Touch && c.area.w > 5.0 * c.unit, c.bubble, c.bags, c.rng);
                }
                c.bubble.at_once();
            } else {
                c.bubble.hush();
            }
        }
        let (t, s) = (c.t, self.side);
        // (Before it goes it stretches: they make room for that in good time, or the curl would push them up all at once.)
        self.high = 0.18 * smooth(0.08, 0.42, t);
        if c.at(0.05) {
            c.sound(Sound::Ga, 1.15, 0.40);
        }
        if c.at(len - 0.07) {
            c.sound(Sound::Pop, 1.1, 0.5);
            for x in [-0.12, 0.12] {
                c.fx.pop(Bit::Star, vec2(x, 0.5), c.rng);
            }
        }
        let i = (s < 0.0) as usize;
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.0, 0.0);
        if self.then == Ask::Quit {
            // Waves, and its eyes fall shut, as if the nightcap were on already.
            wear(p, t, mien::HAPPY, &[(0.16, 0.08, mien::SLEEPY), (0.25, 0.08, mien::ASLEEP)]);
            wave(p, t * 1.55 + 0.12, 0.85, i);
            p.head.z -= 0.22 * s * smooth(0.20, 0.39, t);
            p.squash = k!(t; 0.33 1, 0.46 0.82, 0.56 1.25);
            p.size = 1.0 - smooth(0.46, 0.60, t);
        } else {
            // One wave, a wink, turns, ducks, and is a dot.
            wear(p, t, if s > 0.0 { mien::WINK } else { mien::WINK.flip() }, &[(0.30, 0.10, mien::TICKLED)]);
            wave(p, t * 1.7 + 0.12, 0.9, i);
            p.yaw = -2.2 * s * smooth(0.25, 0.57, t);
            p.squash = k!(t; 0.32 1, 0.47 0.84, 0.58 1.22);
            p.size = 1.0 - smooth(0.52, 0.66, t);
            p.tail.x = osc(t, 7.0) * hold(t - 0.32, 0.28, 0.05, 0.1);
        }
        // It shrinks towards its middle, not into the ground.
        p.at.y = 0.55 * (1.0 - p.size);
        for w in &mut p.wing {
            w.raise *= 1.0 - part(len - 0.30, len - 0.12, t);
        }
        if t >= len {
            self.gone = Some(0.0);
            c.pose.size = 0.0;
        }
        Flow::Stay
    }
}
