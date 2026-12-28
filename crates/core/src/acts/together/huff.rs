//! Poked in the middle of something. The spot gives as ever; then it looks at them askance, for one second it does nothing, and then it
//! goes on, as if they were not there. When they do that for the third time it cannot help laughing. Of all that companions like it do,
//! people praise this most.
use crate::acts::keys::osc;
use crate::acts::Ctx;
use crate::mien;
use crate::pose::Pose;
use crate::synth::Sound;
use crate::util::hold;

/// How long it looks at them, and how long it laughs; and how soon after the last one a poke is one more of them.
const LOOKS: f32 = 1.0;
const LAUGHS: f32 = 1.2;
const AGAIN: f32 = 8.0;
/// Every third time.
const TICKLES: u32 = 3;

pub struct Huff {
    t: f32,
    /// How often they have poked it in a row; the side they do it from.
    n: u32,
    side: f32,
    /// People do not like it cheeky, or it has no heart for that.
    meek: bool,
}

impl Default for Huff {
    fn default() -> Self {
        Huff { t: 99.0, n: 0, side: 1.0, meek: false }
    }
}

impl Huff {
    /// In every step.
    pub fn step(&mut self, c: &mut Ctx) {
        self.t += c.dt;
        if c.poke.is_none() {
            return;
        }
        self.n = if self.t < AGAIN { self.n + 1 } else { 1 };
        (self.t, self.meek) = (0.0, c.settings.sass == 0 || c.mood.level < 20.0);
        self.side = c.hand.pointer.map_or(self.side, |p| if p.x < c.spot.x { -1.0 } else { 1.0 });
        if self.laughs() {
            c.sound(Sound::Chuckle, 1.1, 0.7);
        }
    }
    fn laughs(&self) -> bool {
        self.n % TICKLES == 0
    }
    fn secs(&self) -> f32 {
        if self.n == 0 || self.meek && !self.laughs() { 0.0 } else if self.laughs() { LAUGHS } else { LOOKS }
    }
    /// It has stopped for that: its own time stands still.
    pub fn stops(&self) -> bool {
        self.t < self.secs()
    }
    /// Last of all in a step: laid over whatever it does.
    pub fn wear(&self, p: &mut Pose) {
        let secs = self.secs();
        if self.t >= secs + 0.2 || secs == 0.0 {
            return;
        }
        let k = hold(self.t, secs + 0.2, 0.10, 0.22);
        if self.laughs() {
            mien::LAUGH.on(p, k);
            p.squash += 0.035 * osc(self.t, 5.5) * k;
            p.wing.iter_mut().for_each(|w| w.raise += 0.20 * k);
        } else {
            // Its head stays with what it does; only its eyes come over, and its cheeks swell a little.
            mien::HUFFY.strong(0.8).looking(self.side, 0.15).on(p, k);
            p.head.y += 0.22 * self.side * k;
            p.head.z -= 0.05 * self.side * k;
            p.squash -= 0.02 * k;
        }
    }
}
