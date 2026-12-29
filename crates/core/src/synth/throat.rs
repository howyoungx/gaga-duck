//! A throat that gets tired. Quacking on and on it grows quieter and duller, and in the end half of the time only the beak
//! moves; but not when that was pinched: however long somebody goes on clicking, each time it answers, and nobody has to
//! listen to forty equal quacks.
use super::level::db;
use super::{Cue, Sound};
use crate::util::{part, Rng};

/// What was heard within the last six seconds or so, all of it together, and when that was.
#[derive(Clone, Copy, Debug, Default)]
struct Heat(f32, f64);

impl Heat {
    /// So much more. Returns how tiring it is by now: 0 up to four in six seconds, 1 after some twenty in a row.
    fn add(&mut self, much: f32, now: f64) -> f32 {
        *self = Heat(self.0 * (-(now - self.1).max(0.0) as f32 / 6.0).exp() + much, now);
        part(4.0, 12.0, self.0)
    }
}

#[derive(Clone, Debug)]
pub struct Throat {
    voice: Heat,
    flesh: Heat,
    rng: Rng,
    /// Its beak was pinched, and nothing has been heard yet.
    asked: bool,
}

impl Default for Throat {
    fn default() -> Self {
        Throat { voice: Heat::default(), flesh: Heat::default(), rng: Rng::new(6), asked: false }
    }
}

impl Throat {
    /// A pinch of its beak is a question: however tired it is, the first thing heard after that does not fail.
    pub fn asked(&mut self) {
        self.asked = true;
    }
    /// Goes over the sounds that begin now, on their way out. `now`: seconds, by any clock.
    pub fn tire(&mut self, cues: &mut Vec<Cue>, now: f64) {
        cues.retain_mut(|c| {
            if c.dull < 0.0 {
                c.dull = 0.0;
                return true;
            }
            if c.sound.is_voice() {
                // A murmur is less of a strain than a quack.
                let k = self.voice.add(c.gain, now);
                c.gain *= db(-9.0 * k);
                c.dull = 0.55 * k;
                // (Held shut its beak cannot move either: then what it mumbles is all there is of it.)
                return c.sound == Sound::Muffled || std::mem::take(&mut self.asked) || !self.rng.chance(0.5 * k);
            }
            // Flesh gets quieter, too, but it never fails to answer.
            let much = match c.sound {
                Sound::SquishIn | Sound::SquishOut | Sound::Stretch => 0.0,
                s if s.is_flesh() => 1.0,
                _ => return true,
            };
            c.gain *= db(-6.0 * self.flesh.add(much, now));
            true
        });
    }
}
