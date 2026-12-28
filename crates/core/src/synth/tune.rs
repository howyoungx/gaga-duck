//! Little tunes on a music box.
//!
//! Its name is a melody: GA-GA, the notes G and A. Every tune is made of it. In the evening it comes down the stairs
//! step by step, slower and slower; in the morning it climbs up again; backwards it walks away and stops on D, which
//! wants to go on - and there it begins when it comes home. Only C D E G A are used, the notes the duangs are tuned
//! to as well, so nothing ever quarrels.
use super::level::db;
use super::Sound::{self, *};
use super::RATE;
use crate::util::Rng;
use std::f32::consts::{PI, TAU};
use wide::f32x4;

pub struct Tune {
    /// Loudness, as in recipe.rs.
    pub level: f32,
    /// Milliseconds from one beat to the next, and how much is added from beat to beat: it gets sleepy.
    pub beat: f32,
    pub slow: f32,
    /// Milliseconds the last note is given to die away.
    pub rest: f32,
    /// How long its bars ring: 1 a music box, 4 a clock.
    pub ring: f32,
    /// When (beats), which note (semitones from C5), how strong (0 to 1).
    pub notes: &'static [(f32, i8, f32)],
}

const G3: i8 = -17;
const A3: i8 = -15;
const C4: i8 = -12;
const E4: i8 = -8;
const G4: i8 = -5;
const A4: i8 = -3;
const C5: i8 = 0;
const D5: i8 = 2;
const E5: i8 = 4;
const G5: i8 = 7;
const A5: i8 = 9;
const C6: i8 = 12;
const E6: i8 = 16;
const G6: i8 = 19;

pub fn tune(s: Sound) -> Option<Tune> {
    Some(match s {
        Ding => Tune { level: -30.0, beat: 0.0, slow: 0.0, rest: 700.0, ring: 1.0, notes: &[(0.0, C6, 1.0)] },
        Fanfare => Tune { level: -29.0, beat: 92.0, slow: 0.0, rest: 900.0, ring: 1.0, notes: &[
            (0.0, G4, 0.6), (1.0, A4, 0.6), (2.0, G5, 0.65), (3.0, A5, 0.7),
            (4.0, C6, 1.0), (4.0, G5, 0.6), (4.0, E5, 0.55), (4.0, C4, 0.65), (6.5, C6, 0.6), (6.5, G5, 0.4), (7.25, C6, 0.7), (7.25, G5, 0.45),
            (8.0, E6, 1.0), (8.0, C6, 0.55), (8.0, G5, 0.55), (8.0, C5, 0.5), (8.0, C4, 0.7),
            (9.5, G6, 0.3), (10.1, E6, 0.26), (10.7, G6, 0.22), (11.3, E6, 0.18), (11.9, G6, 0.14)] },
        Lullaby => Tune { level: -35.0, beat: 140.0, slow: 5.0, rest: 1100.0, ring: 1.0, notes: &[
            (0.0, G5, 0.65), (0.0, C4, 0.45), (2.0, A5, 0.5), (3.0, E5, 0.6), (3.0, A3, 0.4), (5.0, G5, 0.45),
            (6.0, D5, 0.52), (6.0, G3, 0.36), (8.0, E5, 0.4), (9.0, C5, 0.45), (9.0, C4, 0.33), (9.0, E4, 0.22)] },
        Morning => Tune { level: -31.0, beat: 150.0, slow: 0.0, rest: 800.0, ring: 1.0, notes: &[
            (0.0, G4, 0.55), (0.67, A4, 0.5), (1.0, G4, 0.55), (1.67, A4, 0.6), (2.0, C5, 0.8), (2.0, C4, 0.45), (3.0, E5, 0.7), (3.67, D5, 0.5),
            (4.0, E5, 0.7), (5.0, G5, 0.95), (5.0, E4, 0.45), (6.0, A5, 0.55), (6.67, G5, 0.5), (7.0, C6, 0.75), (7.0, E5, 0.4), (7.0, C5, 0.35)] },
        Farewell => Tune { level: -33.0, beat: 185.0, slow: 9.0, rest: 1050.0, ring: 1.0, notes: &[
            (0.0, A5, 0.75), (0.0, C4, 0.45), (1.0, G5, 0.65), (2.5, A5, 0.55), (2.5, E4, 0.35), (3.5, G5, 0.45),
            (5.0, E5, 0.42), (5.0, A3, 0.33), (6.2, D5, 0.32), (6.2, G3, 0.22)] },
        Return => Tune { level: -31.0, beat: 118.0, slow: 0.0, rest: 900.0, ring: 1.0, notes: &[
            (0.0, D5, 0.45), (1.33, E5, 0.5), (2.0, G5, 0.65), (3.33, A5, 0.6), (4.0, G5, 0.66), (5.33, A5, 0.72),
            (6.0, C6, 1.0), (6.0, E5, 0.5), (6.0, C4, 0.5), (8.0, G5, 0.55), (9.33, A5, 0.6), (10.0, E6, 0.85), (10.0, G5, 0.4), (10.0, C5, 0.4)] },
        // Three strokes of a small clock, each a little further away.
        Midnight => Tune { level: -33.0, beat: 170.0, slow: 0.0, rest: 1900.0, ring: 4.0, notes: &[
            (0.0, C4, 0.80), (0.0, C5, 0.80), (0.0, E5, 0.22), (0.0, G5, 0.30), (0.0, C6, 0.22),
            (4.5, C4, 0.68), (4.5, C5, 0.68), (4.5, E5, 0.19), (4.5, G5, 0.26), (4.5, C6, 0.19),
            (9.0, C4, 0.58), (9.0, C5, 0.58), (9.0, E5, 0.16), (9.0, G5, 0.22), (9.0, C6, 0.16)] },
        _ => return None,
    })
}

/// A steel bar rings in four tones at once: how many times the note, how strong, ms until a third is left.
const TIMES: [f32; 4] = [1.0, 2.0, 2.756, 5.404];
const LEVEL: [f32; 4] = [1.0, 0.10, 0.10, 0.045];
const RING: [f32; 4] = [300.0, 180.0, 70.0, 25.0];

/// Strikes a bar that rings `long` times as long as one of a music box; `stop` samples later a finger is laid on it.
fn strike(out: &mut [f32], note: i8, strength: f32, long: f32, stop: usize) {
    let up = (note as f32 / 12.0).exp2();
    let w = TIMES.map(|t| (TAU * 523.25 * up * t / RATE as f32).min(3.0));
    // Every next sample follows from the last two: a tone that dies away for the price of two multiplications.
    let ring = |ms: [f32; 4]| {
        let die = ms.map(|ms| (-1000.0 / (ms * RATE as f32)).exp());
        (f32x4::from(std::array::from_fn(|i| 2.0 * die[i] * w[i].cos())), f32x4::from(die.map(|d| d * d)))
    };
    // A harder blow wakes more of the high tones; those too high for us stay out.
    let level: [f32; 4] = std::array::from_fn(|i| if w[i] > 1.2 { 0.0 } else { strength * LEVEL[i] * if i > 0 { 0.4 + 0.6 * strength } else { 1.0 } });
    let (mut a, mut b) = (f32x4::ZERO, f32x4::from(std::array::from_fn(|i| -level[i] * w[i].sin())));
    let (free, held) = out.split_at_mut(stop.min(out.len()));
    // Small bars are quiet sooner.
    for (out, (k, d)) in [(free, ring(RING.map(|ms| ms * long / up.sqrt()))), (held, ring([30.0; 4]))] {
        for o in out {
            *o += a.reduce_add();
            (a, b) = (k * a - d * b, a);
        }
    }
}

impl Tune {
    fn when(&self, beat: f32) -> f32 {
        beat * (self.beat + self.slow * beat)
    }
    pub fn end(&self) -> f32 {
        self.notes.iter().map(|n| self.when(n.0)).fold(0.0, f32::max) + self.rest
    }
    pub fn play(&self, out: &mut [f32], rng: &mut Rng) {
        // No two evenings alike: a little sooner, a little later, a little softer.
        let mut late = |beat: f32| if beat > 0.0 { rng.range(-5.0, 5.0) } else { 0.0 };
        let at: Vec<usize> = self.notes.iter().map(|n| ((self.when(n.0) + late(n.0)) * RATE as f32 / 1000.0) as usize).collect();
        for (i, &(_, note, strength)) in self.notes.iter().enumerate() {
            // Neighbours ringing together would rattle, so the next one silences the last.
            let next = (i + 1..at.len()).filter(|&j| (self.notes[j].1 - note).abs() <= 2 && at[j] > at[i]).map(|j| at[j]).min();
            strike(&mut out[at[i]..], note, strength * db(rng.range(-1.0, 1.0)), self.ring, next.map_or(usize::MAX, |j| j - at[i]));
        }
        // What still rings when its time is up goes out softly.
        let n = (self.rest * 0.6 * RATE as f32 / 1000.0) as usize;
        let from = out.len() - n;
        for (i, o) in out[from..].iter_mut().enumerate() {
            *o *= 0.5 + 0.5 * (PI * i as f32 / n as f32).cos();
        }
    }
}
