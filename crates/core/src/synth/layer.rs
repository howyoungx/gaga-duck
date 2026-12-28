//! One layer of a sound: something that buzzes, rings or hisses, shaped by a beak that opens and shuts.
use super::level::{db, loud};
use super::{Ring, RATE};
use crate::util::{lerp, smooth, Rng};
use std::f32::consts::{PI, TAU};
use wide::f32x4;

/// A line through points (where, value), soft between them; `where` runs from 0 to 1 over the layer.
pub type Curve = &'static [(f32, f32)];
/// Resonances side by side, four at most: Hz, sharpness, gain.
pub type Bands = &'static [(f32, f32, f32)];

pub fn along(c: Curve, u: f32) -> f32 {
    match c.iter().position(|p| u < p.0) {
        Some(0) => c[0].1,
        Some(i) => lerp(c[i - 1].1, c[i].1, smooth(c[i - 1].0, c[i].0, u)),
        None => c[c.len() - 1].1,
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    /// Narrow pulses, as a reed or a throat makes them; how wide, in ms: the narrower, the brighter.
    Reed(f32),
    /// A pure tone, roughened by a second one: that one's pitch as a multiple, how much of it, and how many ms
    /// it lasts (0: for ever).
    Tone(f32, f32, f32),
    /// Hiss.
    Air,
    /// Single grains falling at random, so many a second: crumbs, feathers, egg shell.
    Grain(f32),
}

/// The same layer again and again: how often (eight at most), ms from one to the next, ms of disorder in that,
/// semitones and decibels from one to the next.
#[derive(Clone, Copy)]
pub struct Again(pub u32, pub f32, pub f32, pub f32, pub f32);

#[derive(Clone, Copy)]
pub struct Layer {
    pub from: Source,
    /// Milliseconds: its beginning and its length; how fast it comes and goes; after how long it has faded to a
    /// third in between (0: it does not fade).
    pub at: f32,
    pub len: f32,
    pub rise: f32,
    pub fall: f32,
    pub fade: f32,
    /// Pitch, and how that moves, in semitones. For hiss the resonances move instead; at 440 they are as written.
    pub hz: f32,
    pub bend: Curve,
    /// A wobble: how it goes, from its lowest point on; how many semitones; and how much the beak goes along.
    pub wobble: (Ring, f32, f32),
    pub bands: Bands,
    /// The beak, 0 shut to 1 wide open: brighter, higher and louder as it opens.
    pub open: Curve,
    /// Is that a real beak, one to be seen (`mouth`)?
    pub beak: bool,
    /// The rasp in a duck's voice: every second pulse is weaker by this much, and none comes quite on time.
    pub rasp: f32,
    /// Breath in the voice, 0 to 1.
    pub breath: f32,
    /// Flutter: times a second, depth. It gets faster and slower with `bend`, as wings do.
    pub flutter: [f32; 2],
    /// Loudness, measured, against the other layers of the sound.
    pub db: f32,
    pub again: Again,
}

pub const PLAIN: Layer = Layer {
    from: Source::Air, at: 0.0, len: 100.0, rise: 5.0, fall: 30.0, fade: 0.0, hz: 440.0, bend: &[(0.0, 0.0)],
    wobble: (Ring::steady(0.0), 0.0, 0.0), bands: &[], open: &[(0.0, 1.0)], beak: false, rasp: 0.0, breath: 0.0, flutter: [0.0; 2], db: 0.0,
    again: Again(1, 0.0, 0.0, 0.0, 0.0),
};

/// What makes one take differ from the next.
pub struct Take {
    pub rng: Rng,
    /// Semitones, the size of the throat, how far the melody of the voice swings, how long everything takes
    /// (but it begins on time).
    pub pitch: f32,
    pub throat: f32,
    pub swing: f32,
    pub pace: f32,
    /// What sets the repetitions of a layer apart: how late each is (0 to 1), and how far off pitch, in semitones. The
    /// same for all layers, or a beak and the bowl it hits would be heard one after the other.
    pub apart: [(f32, f32); 8],
    /// How rough a tone is, how the layers are mixed: 1 is as written.
    pub colour: f32,
    /// How far the beak opens: 1 is as written. Nobody sees that, it is only heard.
    pub open: f32,
}

/// Comes and goes along half a wave: no edge to hear.
fn ease(x: f32) -> f32 {
    0.5 - 0.5 * (x.clamp(0.0, 1.0) * PI).cos()
}

/// Pitch and beak are looked at this often (samples); loudness glides in between.
const BLOCK: usize = 32;
const MS: f32 = RATE as f32 / 1000.0;

impl Layer {
    /// Milliseconds until the last of it is over.
    pub fn end(&self) -> f32 {
        self.at + self.len + (self.again.0 - 1) as f32 * self.again.1 + if self.again.0 > 1 { self.again.2 } else { 0.0 }
    }
    fn beak(&self, t: f32) -> f32 {
        let (ring, _, much) = self.wobble;
        (along(self.open, t / self.len) + much * ring.at(t / 1000.0)).clamp(0.0, 1.0)
    }
    fn shape(&self, t: f32) -> f32 {
        ease(t / self.rise) * ease((self.len - t) / self.fall) * if self.fade > 0.0 { (-(t - self.rise).max(0.0) / self.fade).exp() } else { 1.0 }
    }
    /// How far the beak is seen open, `t` ms into the sound.
    pub fn mouth(&self, t: f32) -> f32 {
        if !self.beak { return 0.0; }
        let t = t - self.at;
        let k = if self.again.1 > 0.0 { (t / self.again.1).floor().clamp(0.0, (self.again.0 - 1) as f32) } else { 0.0 };
        let t = t - k * self.again.1;
        if (0.0..self.len).contains(&t) { self.beak(t) * ease(t / self.rise) * ease((self.len - t) / self.fall) } else { 0.0 }
    }

    pub fn add(&self, out: &mut [f32], take: &mut Take) {
        let from = (self.at * MS) as usize;
        let mut own = vec![0.0; (((self.end() - self.at) * MS) as usize + BLOCK).min(out.len() - from)];
        for k in 0..self.again.0 {
            let (late, off) = take.apart[k as usize];
            let k = k as f32;
            let from = ((k * self.again.1 + late * self.again.2) * MS) as usize;
            let semis = take.pitch + off + k * self.again.3;
            let gain = db(k * self.again.4 + take.rng.range(-0.6, 0.6));
            if from < own.len() {
                self.once(&mut own[from..], semis, gain, take);
            }
        }
        // Loudness is set by measuring, so that the balance stays when a resonance is moved.
        let gain = db(self.db + 6.0 * (take.colour - 1.0) * take.rng.range(-1.0, 1.0) - loud(&own));
        for (o, x) in out[from..].iter_mut().zip(own) {
            *o += x * gain;
        }
    }

    fn once(&self, out: &mut [f32], semis: f32, gain: f32, take: &mut Take) {
        let Layer { from, hz, .. } = *self;
        let n = ((self.len * take.pace * MS) as usize).min(out.len());
        let voiced = matches!(from, Source::Reed(_) | Source::Tone(..));
        // No throat holds a note quite still.
        let (drift, phase) = (take.rng.range(3.0, 7.0), take.rng.range(0.0, TAU));
        let (mut ph, mut ph2, mut pulse, mut hurry, mut weak) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, false);
        let (mut z1, mut z2, mut low) = (f32x4::ZERO, f32x4::ZERO, 0.0f32);
        let (mut level, mut turn) = (0.0, 0.0f32);
        for (i, out) in out[..n].chunks_mut(BLOCK).enumerate() {
            let t = (i * BLOCK) as f32 / MS / take.pace;
            let bend = along(self.bend, t / self.len) * take.swing + self.wobble.1 * self.wobble.0.at(t / 1000.0) + semis;
            let bend = ((bend + if voiced { 0.12 * (drift * t * TAU / 1000.0 + phase).sin() } else { 0.0 }) / 12.0).exp2();
            let open = self.beak(t) * take.open;
            let (mut a1, mut a2, mut a3, mut g) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
            for (j, &(f, q, gain)) in self.bands.iter().enumerate() {
                let f = f * (0.65 + 0.35 * open) * take.throat * if voiced { 1.0 } else { bend * hz / 440.0 };
                let w = (PI * f.min(15000.0) / RATE as f32).tan();
                a1[j] = 1.0 / (1.0 + w * (w + 1.0 / q));
                a2[j] = w * a1[j];
                a3[j] = w * a2[j];
                g[j] = gain / q;
            }
            let (a1, a2, a3, g) = (f32x4::from(a1), f32x4::from(a2), f32x4::from(a3), f32x4::from(g));
            let dull = 1.0 - (-TAU * (600.0 + 6400.0 * open * open) / RATE as f32).exp();
            let next = {
                let t = t + BLOCK as f32 / MS / take.pace;
                let [f, deep] = self.flutter;
                turn = (turn + f * bend * BLOCK as f32 / RATE as f32).fract();
                gain * self.shape(t) * (0.3 + 0.7 * self.beak(t)) * (1.0 - deep * (0.5 + 0.5 * (TAU * turn).cos()))
            };
            let slope = (next - level) / BLOCK as f32;
            let step = hz * bend / RATE as f32;
            let rough = match from {
                Source::Tone(_, much, die) => much * take.colour * if die > 0.0 { (-t / die).exp() } else { 1.0 },
                _ => 0.0,
            };
            for o in out {
                ph += step * hurry;
                if ph >= 1.0 {
                    ph -= 1.0;
                    weak = !weak;
                    pulse = (1.0 - 0.1 * take.rng.unit()) * if weak { 1.0 - self.rasp } else { 1.0 };
                    hurry = 1.0 + self.rasp * take.rng.range(-0.05, 0.05);
                }
                let hiss = if voiced && self.breath == 0.0 { 0.0 } else { take.rng.range(-1.0, 1.0) };
                let x = match from {
                    Source::Reed(ms) => {
                        let w = ph / (ms * 0.001 * hz * bend);
                        if w < 1.0 { pulse * (1.0 - (TAU * w).cos()) } else { 0.0 }
                    }
                    Source::Tone(ratio, ..) => {
                        ph2 = (ph2 + step * ratio).fract();
                        (TAU * ph + rough * (TAU * ph2).sin()).sin()
                    }
                    Source::Air => hiss,
                    // What breaks, breaks in many small pieces and a few big ones.
                    Source::Grain(many) => if take.rng.unit() * (RATE as f32) < many { hiss * hiss * hiss * 8.0 } else { 0.0 },
                };
                // Breath rushes while the reed is open: it comes with every pulse.
                let x = if voiced { x + self.breath * (hiss * (1.0 - 0.7 * ph) - x) } else { x };
                let y = if self.bands.is_empty() {
                    x
                } else {
                    // Four state variable filters abreast: steady however fast they are moved.
                    let v3 = f32x4::splat(x) - z2;
                    let v1 = a1 * z1 + a2 * v3;
                    let v2 = z2 + a2 * z1 + a3 * v3;
                    z1 = v1 + v1 - z1;
                    z2 = v2 + v2 - z2;
                    (v1 * g).reduce_add()
                };
                low += dull * (y - low);
                level += slope;
                *o += low * level;
            }
        }
    }
}
