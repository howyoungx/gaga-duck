//! Many sounds at once, left and right, as one row of numbers.
use gaga_core::synth::{keep, render, Cue, Sound, RATE};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_4, SQRT_2};
use std::sync::Arc;

/// One channel, ready to be played. 16 bits take half the memory, and nobody hears it.
pub type Wave = Arc<[i16]>;

/// The oldest voice makes room for more than this many.
const VOICES: usize = 16;
/// A voice that has to stop fades out within this many seconds: cut off, it would click.
const FADE: f32 = 0.015;

/// `take`: with every number it is a little different.
pub fn cook(cue: &Cue, take: u32) -> Wave {
    render(cue, take).iter().map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16).collect()
}

#[derive(Default)]
struct Stock {
    ready: VecDeque<Wave>,
    /// How many are being made to lie here, and how many have ever been made of this sound.
    coming: usize,
    takes: u32,
}

/// Sounds that lie ready, of every kind that was needed so far. Each is played once, and another one made in its
/// place: so nobody ever hears the same one twice.
pub struct Shelf(Vec<Stock>);

impl Default for Shelf {
    fn default() -> Self {
        Shelf(Sound::all().map(|_| Stock::default()).collect())
    }
}

impl Shelf {
    /// One to play. None: it has to be made first.
    pub fn take(&mut self, s: Sound) -> Option<Wave> {
        self.0[s as usize].ready.pop_front()
    }
    pub fn put(&mut self, s: Sound, w: Wave) {
        let k = &mut self.0[s as usize];
        k.coming = k.coming.saturating_sub(1);
        k.ready.push_back(w);
    }
    /// The number of the next one to be made.
    pub fn number(&mut self, s: Sound) -> u32 {
        let k = &mut self.0[s as usize];
        k.takes += 1;
        k.takes - 1
    }
    /// The numbers of those that have to be made now, for as many to lie ready as this sound needs.
    pub fn missing(&mut self, s: Sound) -> Vec<u32> {
        let k = &mut self.0[s as usize];
        let n = (keep(s) as usize).saturating_sub(k.ready.len() + k.coming);
        k.coming += n;
        (0..n).map(|_| self.number(s)).collect()
    }
}

struct Voice {
    wave: Wave,
    /// Samples until it begins.
    wait: usize,
    /// In samples of the wave; every sample that is played goes `step` further.
    at: f64,
    step: f64,
    /// Left and right.
    gain: [f32; 2],
    /// Goes from 1 to 0 when it has to stop, by `fade` with every sample.
    level: f32,
    fade: f32,
}

impl Voice {
    fn next(&mut self) -> [f32; 2] {
        if self.wait > 0 {
            self.wait -= 1;
            return [0.0; 2];
        }
        let i = self.at as usize;
        let Some(&a) = self.wave.get(i) else { return [0.0; 2] };
        let b = self.wave.get(i + 1).copied().unwrap_or(0);
        let k = (self.at - i as f64) as f32;
        self.at += self.step;
        let v = (a as f32 + (b as f32 - a as f32) * k) * self.level;
        self.level = (self.level - self.fade).max(0.0);
        self.gain.map(|g| v * g)
    }
    fn over(&self) -> bool {
        self.at >= self.wave.len() as f64 || self.level <= 0.0
    }
    fn stop(&mut self) {
        self.fade = 1.0 / (FADE * RATE as f32);
    }
}

#[derive(Default)]
pub struct Mixer {
    voices: Vec<Voice>,
}

impl Mixer {
    /// `wait`: so many samples from the next one on. (The cue's own `delay` counts from when it was sent; only the
    /// caller knows how long ago that was.)
    pub fn play(&mut self, wave: Wave, cue: &Cue, volume: f32, wait: usize) {
        let gain = (cue.gain * volume).clamp(0.0, 1.0);
        if wave.is_empty() || gain <= 0.0 {
            return;
        }
        if self.voices.iter().filter(|v| v.fade == 0.0).count() >= VOICES {
            if let Some(v) = self.voices.iter_mut().find(|v| v.fade == 0.0 && v.wait == 0) {
                v.stop();
            }
        }
        // As loud on one side as in the middle.
        let side = (cue.pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
        let gain = [side.cos(), side.sin()].map(|g| g * SQRT_2 * gain);
        self.voices.push(Voice { wave, wait, at: 0.0, step: cue.speed().clamp(0.25, 4.0) as f64, gain, level: 1.0, fade: 0.0 });
    }
    /// Ends all of them, and forgets those that have not begun.
    pub fn hush(&mut self) {
        self.voices.retain(|v| v.wait == 0);
        self.voices.iter_mut().for_each(Voice::stop);
    }
    pub fn silent(&self) -> bool {
        self.voices.is_empty()
    }
    /// The next piece of all voices together.
    pub fn fill(&mut self, out: &mut [[i16; 2]]) {
        for o in out {
            let mut sum = [0.0f32; 2];
            for v in &mut self.voices {
                let [l, r] = v.next();
                sum = [sum[0] + l, sum[1] + r];
            }
            *o = sum.map(|v| soft(v / 32767.0));
        }
        self.voices.retain(|v| !v.over());
    }
}

/// Quiet things stay as they are; what would be too loud is bent instead of cut.
fn soft(v: f32) -> i16 {
    const KNEE: f32 = 0.7;
    let l = v.abs();
    let l = if l <= KNEE { l } else { KNEE + (1.0 - KNEE) * ((l - KNEE) / (1.0 - KNEE)).tanh() };
    (l.copysign(v) * 32767.0) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(pitch: f32, gain: f32) -> Cue {
        Cue::new(Sound::Quack, pitch, gain)
    }
    fn wave(n: usize, v: impl Fn(usize) -> i16) -> Wave {
        (0..n).map(v).collect()
    }
    fn both(m: &mut Mixer, n: usize) -> Vec<[i16; 2]> {
        let mut o = vec![[0; 2]; n];
        m.fill(&mut o);
        o
    }
    /// What comes out in the middle, where left and right are the same.
    fn play(m: &mut Mixer, n: usize) -> Vec<i16> {
        both(m, n).iter().inspect(|o| assert!((o[0] - o[1]).abs() <= 1)).map(|o| o[0]).collect()
    }

    #[test]
    fn as_made_when_nothing_is_changed() {
        let mut m = Mixer::default();
        m.play(wave(100, |i| i as i16 * 50), &cue(1.0, 1.0), 1.0, 0);
        let o = play(&mut m, 120);
        assert!(o[..100].iter().enumerate().all(|(i, v)| (*v - i as i16 * 50).abs() <= 1));
        assert!(o[100..].iter().all(|v| *v == 0) && m.silent());
    }

    #[test]
    fn higher_is_shorter_and_in_between_is_filled_in() {
        for (pitch, len) in [(2.0, 50), (0.5, 200), (1.25, 80)] {
            let mut m = Mixer::default();
            m.play(wave(100, |i| i as i16 * 100), &cue(pitch, 1.0), 1.0, 0);
            let o = play(&mut m, len - 4);
            assert!(!m.silent());
            for (i, v) in o.iter().enumerate() {
                let want = i as f32 * pitch * 100.0;
                assert!(*v as f32 >= want - 2.0 && *v as f32 <= want + 2.0, "{pitch}: {i} {v} {want}");
            }
            play(&mut m, 8);
            assert!(m.silent());
        }
    }

    #[test]
    fn they_add_up_and_never_break() {
        let mut m = Mixer::default();
        for _ in 0..2 {
            m.play(wave(10, |_| 8000), &cue(1.0, 0.5), 0.5, 0);
        }
        assert!((play(&mut m, 5)[4] - 4000).abs() <= 2);
        for (loud, want) in [(i16::MAX, 1), (i16::MIN + 1, -1)] {
            let mut m = Mixer::default();
            for _ in 0..9 {
                m.play(wave(10, |_| loud), &cue(1.0, 1.0), 1.0, 0);
            }
            let v = play(&mut m, 5)[4] as i32 * want;
            assert!(v > 32_000, "{v}");
        }
    }

    #[test]
    fn begins_on_the_very_sample() {
        let mut m = Mixer::default();
        m.play(wave(10, |_| 1000), &cue(1.0, 1.0), 1.0, 0);
        m.play(wave(10, |_| 1000), &cue(1.0, 1.0), 1.0, 7);
        // Over the end of a piece, too.
        m.play(wave(10, |_| 1000), &cue(1.0, 1.0), 1.0, 33);
        let o = [play(&mut m, 20), play(&mut m, 40)].concat();
        for (i, v) in o.iter().enumerate() {
            let n = (i < 10) as i32 + (7..17).contains(&i) as i32 + (33..43).contains(&i) as i32;
            assert!((*v as i32 - n * 1000).abs() <= 2, "{i}: {v}");
        }
        assert!(m.silent());
    }

    #[test]
    fn left_is_left_and_as_loud_as_the_middle() {
        let power = |pan: f32| {
            let mut m = Mixer::default();
            m.play(wave(9, |_| 10_000), &Cue { pan, ..cue(1.0, 1.0) }, 1.0, 0);
            let [l, r] = both(&mut m, 3)[1].map(|v| v as f32);
            (l, r, l * l + r * r)
        };
        let (l, r, mid) = power(0.0);
        assert!((l - r).abs() <= 1.0);
        for pan in [-1.0, -0.6, 0.3, 1.0, 7.0] {
            let (l, r, p) = power(pan);
            assert!((p / mid - 1.0).abs() < 0.01, "{pan}: {p} {mid}");
            assert_eq!(l < r, pan > 0.0);
        }
        assert!(power(-1.0).1.abs() <= 1.0);
    }

    #[test]
    fn nothing_to_hear_is_no_voice() {
        let mut m = Mixer::default();
        m.play(Arc::from([]), &cue(1.0, 1.0), 1.0, 0);
        m.play(wave(9, |_| 9), &cue(1.0, 1.0), 0.0, 0);
        m.play(wave(9, |_| 9), &cue(1.0, 0.0), 1.0, 0);
        assert!(m.silent());
        assert_eq!(play(&mut m, 3), [0; 3]);
    }

    #[test]
    fn hushed_within_a_blink_without_a_click() {
        let mut m = Mixer::default();
        m.play(wave(RATE as usize, |_| 10_000), &cue(1.0, 1.0), 1.0, 0);
        m.play(wave(RATE as usize, |_| 10_000), &cue(1.0, 1.0), 1.0, 5000);
        play(&mut m, 100);
        m.hush();
        let o = play(&mut m, (0.02 * RATE as f32) as usize);
        assert!(m.silent());
        assert!(o.windows(2).all(|w| (w[0] - w[1]).abs() < 40));
    }

    #[test]
    fn a_crowd_stays_small() {
        let mut m = Mixer::default();
        for _ in 0..100 {
            m.play(wave(RATE as usize, |_| 1000), &cue(1.0, 1.0), 1.0, 0);
            play(&mut m, 441);
        }
        assert!(m.voices.len() <= VOICES + 3, "{}", m.voices.len());
    }

    #[test]
    fn nobody_hears_the_same_one_twice() {
        let mut s = Shelf::default();
        for sound in Sound::all() {
            let stock = keep(sound) as usize;
            let (mut heard, mut coming) = (Vec::new(), Vec::new());
            for _ in 0..20 {
                // Played faster than new ones are made: every other time there is none, and one is made for this moment.
                let n = s.take(sound).map_or_else(|| s.number(sound) as i16, |w| w[0]);
                assert!(!heard.contains(&n), "{sound:?} {n}");
                heard.push(n);
                coming.extend(s.missing(sound));
                assert!(s.0[sound as usize].ready.len() + coming.len() == stock, "{sound:?}");
                for n in coming.drain(..coming.len() / 2) {
                    s.put(sound, wave(3, |_| n as i16));
                }
            }
        }
        // What depends on how far was pulled, and what is long, is never kept.
        assert!(s.missing(Sound::DuangBelly).is_empty() && s.missing(Sound::Lullaby).is_empty());
    }

    #[test]
    fn a_full_shelf_is_small() {
        let bytes: usize = Sound::all().map(|s| keep(s) as usize * cook(&Cue::new(s, 1.0, 1.0), 0).len() * 2).sum();
        assert!((1 << 20..4 << 20).contains(&bytes), "{bytes}");
    }

    #[test]
    fn flesh_wobbles_as_it_is_seen() {
        let cue = |pitch, pull| Cue { pull, ..Cue::new(Sound::DuangCheek, pitch, 1.0) };
        assert!(cook(&cue(1.0, 1.0), 0).len() > cook(&cue(1.0, 0.1), 0).len());
        // Pinched again and again it sounds higher. Its height is in the wave: that is not played any faster.
        let mut m = Mixer::default();
        m.play(wave(100, |_| 1000), &cue(2.0, 0.5), 1.0, 0);
        assert!(play(&mut m, 99).iter().all(|v| (*v - 1000).abs() <= 1));
    }
}
