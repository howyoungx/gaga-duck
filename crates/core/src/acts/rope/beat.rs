//! What is heard, and when. The rope's way is known beforehand, so every sound is ordered a little early and begins to
//! the sample: the chicks peep in the very moment to jump.
use super::chicks::side;
use super::rules::{lead, How, St, PACE, QUICK, SNEEZE};
use super::{Rope, Scene};
use crate::acts::Ctx;
use crate::synth::{Cue, Sound};

/// So long beforehand sounds are ordered (ms).
const EARLY: f64 = 100.0;
/// The loudest part of a whoosh comes so long after its beginning, and should be 20 ms before the feet.
const WHOOSH: f64 = 90.0;
/// A chick's sneeze is higher and shorter than the duck's. It bursts out so long after its beginning (synth/recipe.rs).
const SNEEZE_PITCH: f32 = 1.6;
const BURST: f64 = 430.0 / SNEEZE_PITCH as f64;

/// A sound in a score: when (seconds), what, pitch, gain, and where (-1 left, 1 right).
pub type Note = (f32, Sound, f32, f32, f32);

/// Orders the sounds of a scene that has been going on for `t` seconds: each a little early, so that it is on time.
pub fn read(c: &mut Ctx, t: f32, score: &[Note]) {
    let early = EARLY as f32 / 1000.0;
    order(c, t, score, if t < c.dt { f32::MIN } else { t - c.dt + early }, t + early);
}
/// Orders all of them at once: the score begins now.
pub fn strike(c: &mut Ctx, score: &[Note]) {
    order(c, 0.0, score, f32::MIN, f32::MAX);
}
#[inline(never)]
fn order(c: &mut Ctx, t: f32, score: &[Note], from: f32, to: f32) {
    for &(at, sound, pitch, gain, pan) in score {
        if at >= from && at < to {
            cue(c, sound, pitch, gain, pan, at - t);
        }
    }
}
/// One sound, `delay` seconds from now. (Called, not copied: that keeps the page small.)
#[inline(never)]
pub fn cue(c: &mut Ctx, sound: Sound, pitch: f32, gain: f32, pan: f32, delay: f32) {
    c.cues.push(Cue { pan, delay: delay.max(0.0), ..Cue::new(sound, pitch, gain) });
}

/// What has been ordered for this turn of the rope.
#[derive(Default)]
pub struct Beat {
    /// Turns so far: the chicks take turns, too.
    pub turns: u32,
    peep: bool,
    whoosh: bool,
    tick: bool,
    warned: bool,
    /// The rope has gone by underneath, and that was shown.
    pub felt: bool,
}

impl Beat {
    /// The next turn begins. The very first one begins with the jump itself: too late to call for it.
    pub fn next(&mut self, first: bool) {
        *self = Beat { turns: if first { 0 } else { self.turns + 1 }, peep: first, ..Beat::default() };
    }
}

/// Jumps that were just right play a tune, one after the other. It goes up at first; its five notes never sound wrong,
/// wherever it breaks off.
pub const TUNE: [i32; 16] = [0, 2, 4, 7, 9, 12, 9, 7, 9, 12, 14, 12, 9, 7, 4, 2];
pub fn tone(steps: i32) -> f32 {
    2f32.powf(steps as f32 / 12.0)
}
/// How much faster the rope goes than at the beginning.
pub fn fast(base: f64) -> f32 {
    (PACE[0] / base) as f32
}

impl Rope {
    /// The best moment for the next jump.
    pub(super) fn ideal(&self) -> f64 {
        self.rules.pass_t - lead(self.rules.base)
    }
    /// The turn that goes on now is this one of a phrase; None: no phrase.
    pub(super) fn phrase(&self, which: usize, turn: usize) -> bool {
        self.rules.st() == St::Run && self.rules.phrase == which && self.rules.pi == turn + 1
    }
    /// The left chick has to sneeze: the rope waits.
    pub(super) fn sneezing(&self) -> bool {
        self.phrase(SNEEZE, 3)
    }
    /// Both know that the next turns will be quick.
    pub(super) fn rousing(&self) -> bool {
        self.phrase(QUICK, 1)
    }

    pub(super) fn sounds(&mut self, c: &mut Ctx) {
        if self.scene != Scene::Play || self.rules.st() != St::Run {
            return;
        }
        let (now, pass) = (self.now, self.rules.pass_t);
        let mut order = |sound, at: f64, pitch, gain, pan| {
            let delay = ((at - now) / 1000.0).max(0.0) as f32;
            cue(c, sound, pitch, gain, pan, delay);
            delay
        };
        let who = (self.beat.turns % 2) as usize;
        let hush = if self.close_to_best() { 0.5 } else { 1.0 };
        let ideal = self.ideal();
        if self.sneezing() {
            if !self.beat.peep && ideal - BURST - now <= EARLY {
                self.beat.peep = true;
                order(Sound::Sneeze, ideal - BURST, SNEEZE_PITCH, 0.7, -0.6);
            }
        } else if !self.beat.peep && ideal - now <= EARLY {
            self.beat.peep = true;
            // Whenever a seven comes, it is said the duck's way: people who count along know why.
            let seven = self.rules.n % 10 == 6 && self.people.air.is_none();
            let (sound, pitch) = if seven { (Sound::Ga, 1.75) } else { (Sound::Peep, [1.0, 1.189][who]) };
            let delay = order(sound, ideal, pitch, 0.72 * hush, 0.6 * side(who));
            self.lids.peep[who] = -delay;
            if seven {
                self.quack = Some((who, -delay));
            }
        }
        if self.rousing() && !self.beat.warned {
            self.beat.warned = true;
            for k in 0..3 {
                let at = self.rules.prev_t + self.rules.base * (0.16 + 0.13 * k as f64);
                let who = k % 2;
                self.lids.peep[who] = -order(Sound::Peep, at, [1.12, 1.33][who], 0.5 * hush, 0.6 * side(who));
            }
        }
        // The faster, the higher and louder.
        let fast = fast(self.rules.base);
        let pitch = 0.72 + 0.28 * fast;
        let whoosh = pass - 20.0 - WHOOSH / pitch as f64;
        if !self.beat.whoosh && whoosh - now <= EARLY {
            self.beat.whoosh = true;
            order(Sound::Whoosh, whoosh, pitch, 0.30 + 0.12 * fast, 0.0);
        }
        // It slaps the ground only if nothing is in its way.
        if !self.beat.tick && pass - now <= EARLY && self.rules.over() {
            self.slap(c, self.rules.will(), ((pass - now) / 1000.0).max(0.0) as f32);
        }
    }
    /// The rope slaps the ground under its feet, so many seconds from now, and a bell tells how good that jump was.
    pub(super) fn slap(&mut self, c: &mut Ctx, how: Option<(How, f64)>, delay: f32) {
        if std::mem::replace(&mut self.beat.tick, true) {
            return;
        }
        let mut order = |sound, pitch, gain, late| cue(c, sound, pitch, gain, 0.0, delay + late);
        order(Sound::Tick, 1.0, 0.8, 0.0);
        match how {
            _ if self.people.air.is_some() => {}
            Some((How::Perfect, _)) => {
                let step = TUNE[self.streak as usize % TUNE.len()];
                order(Sound::Ding, tone(step), 0.48, 0.0);
                order(Sound::Ding, tone(step + 7), 0.16, 0.035);
            }
            // Good all the same; but one can hear which way it was off. Too early is thin, and it helps with its wings.
            Some((How::Good, off)) if off < 0.0 => {
                order(Sound::Ding, tone(7), 0.13, 0.0);
                order(Sound::Flap, 1.5, 0.22, 0.0);
            }
            // Too late is dull, and the rope brushes its heels.
            Some((How::Good, _)) => {
                order(Sound::Ding, tone(-5), 0.20, 0.0);
                order(Sound::Step, 1.6, 0.35, 0.01);
            }
            _ => {}
        }
    }
}
