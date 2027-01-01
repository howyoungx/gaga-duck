//! Every sound, made here from nothing.
//!
//! What a shell has to do with a `Cue`: play `render(&cue, take)` at `cue.speed()` times its speed. Making a sound is quick
//! (a quack 0.3 ms, a duang 1 to 4, a tune up to 6; about twice that in a browser), keeping it is not cheap: a second is
//! 176 KB as f32, half of that as i16. So shells keep little, `keep` says how much of each:
//! - `cue.special()`: made for this one moment (how far flesh was pulled, how it rings, how tired the throat is). What lies
//!   ready will not do. Render it when it is needed and throw it away.
//! - Tunes, `Snore` and `Yawn` are long, and they never come as a surprise, nor do things that happen once in a while. Make
//!   them a moment before, one at a time (at most 0.6 MB), and throw them away.
//! - Everything else has to be there at once: 4 takes of what lasts under a quarter of a second, for that comes often,
//!   2 of the rest. Together 5.3 MB, with a long one 5.9 MB; 6 MB is the limit.
//!
//! Takes can be counted up for ever, each is different. A shell that makes take n + 4 in an idle moment after take n
//! was played never repeats itself.
use crate::rig::Region;
use crate::util::Rng;
use glam::Vec3;
use std::f32::consts::TAU;

mod layer;
mod level;
mod recipe;
mod throat;
mod tune;

pub use level::loud;
pub use recipe::speak;
pub use throat::Throat;

/// All the sounds there are. The order is the number the shells know them by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Sound {
    /// The voice: the big quack, a short one, startled, hurt, through a shut beak, whispered, content mumbling, a chick's peep.
    Quack, Ga, Surprise, Wronged, Muffled, Whisper, Chuckle, Peep,
    /// Let go after a pull, one for each part of it.
    DuangCheek, DuangBelly, DuangHead, DuangWing, DuangTail, DuangFoot,
    /// Flesh taken between the fingers; given back; a rubber squeak.
    SquishIn, SquishOut, Squeak,
    /// A bubble bursts; a puff of air; two wing beats; a step of webbed feet; a landing; sliding; plumage shaken.
    Pop, Puff, Flap, Step, Thud, Slide, Shake,
    /// "A - ah - tshoo": it bursts out 0.43 s after the start. Half a second of a yawn is breath going in, then comes the voice.
    /// One snore is made for a breath of 5 s that has begun 0.3 s ago: in, and after two seconds out.
    Sneeze, Yawn, Snore, Hum, Sigh, Sniff,
    /// Food: pecking (six times, every 92 ms), a crisp bite, chewing, swallowing. The beak is left to whoever eats.
    Nibble, Crunch, Chew, Gulp,
    /// Rope through the air: LOUDEST 90 MS AFTER ITS START, start it that much earlier. Rope on the ground: loudest at once.
    /// Rope around its feet: a twang and three hasty steps, 0.3 s, and then it is down (`Thud`). Something falls on its head.
    Whoosh, Tick, Trip, Bonk,
    /// Bed: cloth moved; the lamp's switch. Egg shell cracking.
    Rustle, Switch, Crack,
    /// Short tunes: something good; a record; good night; good morning; going away; coming back.
    Ding, Fanfare, Lullaby, Morning, Farewell, Return,
    /// Flesh pulled a bit further: one soft notch of a rubber band, higher the further (`Cue::pull`). Very quiet.
    Stretch,
    /// More of the voice: pleased with itself; "gagagaga!"; what bursts out when a beak held shut is let go.
    Proud, Gagaga, Burst,
    /// Things that happen once in a while: an egg opens by itself (the halves part 0.24 s after the start); a grain of corn
    /// drops out of it and rolls; a page torn off the calendar; the clock strikes, a new year; a board is held up.
    Hatch, Kernel, Tear, Midnight, Board,
    /// More about bed: it lands on the desktop and hops twice, down again after 0.30 and 0.45 s; the bubble at its nose bursts.
    Bed, Plop,
    /// Two edges set across in the snow, "tshaaa": loudest at once, and what they have thrown up patters down from 0.35 s on.
    Brake,
}

impl Sound {
    pub const COUNT: usize = Sound::Brake as usize + 1;
    pub fn all() -> impl Iterator<Item = Sound> {
        // Every number below COUNT is one of them.
        (0..Self::COUNT as u8).map(|i| unsafe { std::mem::transmute::<u8, Sound>(i) })
    }
    /// What a part of the duck sounds like when fingers let go of it.
    pub fn duang(r: Region) -> Sound {
        match r {
            Region::CheekL | Region::CheekR => Sound::DuangCheek,
            Region::Belly => Sound::DuangBelly,
            Region::Head | Region::Tuft | Region::Beak => Sound::DuangHead,
            Region::WingL | Region::WingR => Sound::DuangWing,
            Region::Back | Region::Butt => Sound::DuangTail,
            Region::FootL | Region::FootR => Sound::DuangFoot,
        }
    }
    /// Flesh in a hand: how it sounds is different every time.
    fn is_flesh(self) -> bool {
        use Sound::*;
        matches!(self, DuangCheek | DuangBelly | DuangHead | DuangWing | DuangTail | DuangFoot | Stretch)
    }
    /// It comes out of its beak, and there is a voice in it.
    pub(crate) fn is_voice(self) -> bool {
        use Sound::*;
        matches!(self, Quack | Ga | Surprise | Wronged | Muffled | Whisper | Chuckle | Proud | Gagaga | Burst)
    }
}

/// How flesh rings that is let go: the spring that moves the picture. A duang follows it, so that ear and eye count the
/// same wobbles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// Swings a second, and how soon they die down: 0 never, 1 before the first.
    pub hz: f32,
    pub damp: f32,
    /// How fast it sets off, against the speed a free swing has half way: 0 from rest, 1 full tilt.
    pub snap: f32,
}

impl Ring {
    /// The ring of a spring that is `x` off its place at the moment it is let go, and moves by `v` a second.
    pub fn of(hz: f32, damp: f32, x: Vec3, v: Vec3) -> Ring {
        Ring { hz, damp, snap: -x.dot(v) / (TAU * hz * x.length_squared()).max(1e-6) }
    }
    /// A wobble that never dies down.
    const fn steady(hz: f32) -> Ring {
        Ring { hz, damp: 0.0, snap: 0.0 }
    }
    /// Where it is after `t` seconds: at first -1, and in the end 0.
    fn at(self, t: f32) -> f32 {
        let (w, k) = (TAU * self.hz, (1.0 - self.damp * self.damp).sqrt());
        let (s, c) = (w * k * t).sin_cos();
        -(-self.damp * w * t).exp() * (c + (self.damp - self.snap) / k * s)
    }
    fn sane(self) -> Ring {
        Ring { hz: self.hz.clamp(0.5, 20.0), damp: self.damp.clamp(0.02, 0.95), snap: self.snap.clamp(-1.5, 1.5) }
    }
}

/// A sound to be played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    /// 1 is as made. Shells do not use it, they ask for `speed`.
    pub pitch: f32,
    /// 0 to 1.
    pub gain: f32,
    /// -1 left, 0 middle, 1 right.
    pub pan: f32,
    /// Seconds from now until it begins: games know their beat beforehand, so it can be on time to the sample.
    pub delay: f32,
    /// How far the flesh was pulled, 0 hardly to 1 as far as it goes. Only the duangs and `Stretch` ask for it.
    pub pull: f32,
    /// How the flesh rings that was let go; None: as this part does on an ordinary day. Only the duangs ask.
    pub ring: Option<Ring>,
    /// 0 a fresh voice, towards 1 it hardly gets the beak open any more. `Throat` sets it.
    pub dull: f32,
}

impl Cue {
    pub fn new(sound: Sound, pitch: f32, gain: f32) -> Self {
        Cue { sound, pitch, gain, pan: 0.0, delay: 0.0, pull: 0.5, ring: None, dull: 0.0 }
    }
    /// It sings that: however long the song is, its throat does not tire of it (`Throat` puts `dull` back to 0).
    pub fn sung(sound: Sound, pitch: f32, gain: f32) -> Self {
        Cue { dull: -1.0, ..Cue::new(sound, pitch, gain) }
    }
    /// How fast to play what `render` made. The pitch of a duang is built in: played faster, it would wobble faster than
    /// the flesh that is seen.
    pub fn speed(&self) -> f32 {
        if self.sound.is_flesh() { 1.0 } else { self.pitch }
    }
    /// It has to be made for itself, by `render`: a take that lies ready will not do.
    pub fn special(&self) -> bool {
        self.sound.is_flesh() || self.dull > 0.0
    }
}

/// Samples a second.
pub const RATE: u32 = 44_100;

/// Pinched again and again, a part of its body goes up the scale, E, G, A, C...: what to multiply the pitch of its sounds
/// by, the time after `up` times in a row.
pub fn climb(r: Region, up: u32) -> f32 {
    recipe::note(r, up) / recipe::note(r, 0)
}

/// `SquishIn` leads up to `Stretch`, and that to where the duang of a cheek snaps back from. The pitch of the first two for
/// another part, so that they lead up to its duang.
pub fn band(r: Region) -> f32 {
    recipe::note(r, 0) / recipe::note(Region::CheekL, 0)
}

/// Makes what a cue asks for: one channel, -1 to 1, all but `speed`, `gain`, `pan` and `delay`. `take` 0, 1, 2... are takes
/// of the same sound that differ a little.
pub fn render(cue: &Cue, take: u32) -> Vec<f32> {
    let sound = cue.sound;
    let cue = Cue { pitch: cue.pitch.clamp(0.25, 4.0), pull: cue.pull.clamp(0.0, 1.0), ring: cue.ring.map(Ring::sane), ..*cue };
    let mut rng = Rng::new((sound as u64) << 32 | take as u64);
    let mut out = vec![0.0; (span(&cue) * RATE as f32) as usize];
    if let Some(t) = tune::tune(sound) {
        t.play(&mut out, &mut rng);
        level::finish(&mut out, t.level);
        return out;
    }
    let (level, loose, layers) = recipe::recipe(&cue);
    // Its own voice is never twice equally quick. All else keeps time: pictures and games count on it.
    let pace = if layers.iter().any(|l| l.beak) { rng.range(0.95, 1.0) } else { 1.0 };
    let apart = std::array::from_fn(|i| if i == 0 { (0.0, 0.0) } else { (rng.unit(), loose * rng.range(-0.5, 0.5)) });
    // (Whatever has breath in it is its voice.)
    let up = if layers.iter().any(|l| l.breath > 0.0) { recipe::up() } else { 0.0 };
    let mut take = layer::Take {
        pitch: up + loose * rng.range(-1.0, 1.0), throat: rng.range(0.96, 1.04), swing: rng.range(0.85, 1.15), pace, colour: rng.range(0.8, 1.2),
        open: 1.0 - cue.dull.clamp(0.0, 0.9), apart, rng };
    for l in &layers {
        l.add(&mut out, &mut take);
    }
    level::finish(&mut out, level);
    out
}

/// A sound as it lies ready, at pitch 1.
pub fn make(sound: Sound, take: u32) -> Vec<f32> {
    render(&Cue::new(sound, 1.0, 1.0), take)
}

/// How many takes of it should lie ready; 0: make it when it is needed (see the top of this file).
pub fn keep(sound: Sound) -> u32 {
    use Sound::*;
    match length(sound) {
        _ if sound.is_flesh() || matches!(sound, Hatch | Kernel | Tear | Midnight | Board | Bed | Plop | Brake) => 0,
        t if t < 0.25 => 4,
        t if t < 1.2 => 2,
        _ => 0,
    }
}

/// How long it lasts, in seconds, as `make` makes it.
pub fn length(sound: Sound) -> f32 {
    span(&Cue::new(sound, 1.0, 1.0))
}

fn span(cue: &Cue) -> f32 {
    let ms = match tune::tune(cue.sound) {
        Some(t) => t.end(),
        None => recipe::recipe(cue).2.iter().map(|l| l.end()).fold(0.0, f32::max),
    };
    ms / 1000.0
}

/// How far its beak is open `t` seconds after the sound began: 0 shut, 1 wide open. Played at another pitch it also
/// runs at another speed: ask for `t * pitch`.
pub fn mouth(sound: Sound, t: f32) -> f32 {
    recipe::recipe(&Cue::new(sound, 1.0, 1.0)).2.iter().map(|l| l.mouth(t * 1000.0)).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAKES: u32 = 5;

    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0.0, |a, v| a.max(v.abs()))
    }

    #[test]
    fn every_take_can_be_played() {
        for s in Sound::all() {
            for take in 0..TAKES {
                let x = make(s, take);
                let top = peak(&x);
                assert_eq!(x.len(), (length(s) * RATE as f32) as usize, "{s:?}");
                assert!(x.iter().all(|v| v.is_finite()) && top > 0.01, "{s:?} {take} is silent or broken");
                assert!(top <= 0.5, "{s:?} {take} peaks at {top}");
                let mean = x.iter().sum::<f32>() / x.len() as f32;
                assert!(mean.abs() < 0.001, "{s:?} {take} leans to one side: {mean}");
                // It must not jump into its first sample nor out of its last one: that is heard as a click.
                let (first, last) = (x[0].abs(), peak(&x[x.len() - 8..]));
                assert!(first < 0.01 * top && last < 0.01 * top, "{s:?} {take} clicks: {first} {last} of {top}");
            }
        }
    }

    #[test]
    fn all_takes_are_equally_loud_and_the_quack_is_loudest() {
        for s in Sound::all() {
            let want = tune::tune(s).map_or_else(|| recipe::recipe(&Cue::new(s, 1.0, 1.0)).0, |t| t.level);
            // Quieter than this, small speakers at night would keep it to themselves.
            assert!((-37.0..=-24.0).contains(&want), "{s:?} {want}");
            for take in 0..TAKES {
                let got = loud(&make(s, take));
                assert!((got - want).abs() < 1.0, "{s:?} {take}: {got} dB instead of {want}");
            }
        }
    }

    #[test]
    fn takes_differ_and_can_be_had_again() {
        for s in Sound::all() {
            let x: Vec<_> = (0..TAKES).map(|t| make(s, t)).collect();
            assert_eq!(x[0], make(s, 0), "{s:?}");
            for i in 1..x.len() {
                assert!(x[..i].iter().all(|y| *y != x[i]), "{s:?} {i}");
            }
        }
    }

    #[test]
    fn the_beak_opens_with_the_voice_and_shuts_again() {
        for s in Sound::all() {
            let end = length(s);
            for i in -20..=120 {
                let t = end * i as f32 / 100.0;
                let open = mouth(s, t);
                assert!((0.0..=1.0).contains(&open), "{s:?} {t} {open}");
                assert!((t >= 0.0 && t < end) || open == 0.0, "{s:?} gapes at {t}");
            }
        }
        for s in [Sound::Quack, Sound::Ga, Sound::Surprise, Sound::Proud, Sound::Gagaga, Sound::Burst] {
            let most = (0..100).map(|i| mouth(s, length(s) * i as f32 / 100.0)).fold(0.0, f32::max);
            assert!(most > 0.9, "{s:?} opens only {most}");
        }
        for s in [Sound::DuangBelly, Sound::Muffled, Sound::Thud, Sound::Lullaby] {
            assert!((0..100).all(|i| mouth(s, length(s) * i as f32 / 100.0) == 0.0), "{s:?}");
        }
    }

    #[test]
    fn it_is_only_loud_with_an_open_beak() {
        use Sound::*;
        for s in [Quack, Ga, Surprise, Wronged, Whisper, Chuckle, Proud, Gagaga, Burst] {
            for take in 0..12 {
                let x = make(s, take);
                let top = peak(&x);
                for (i, _) in x.iter().enumerate().filter(|(_, v)| v.abs() > 0.5 * top) {
                    let t = i as f32 / RATE as f32;
                    assert!(mouth(s, t) > 0.0, "{s:?} {take} speaks through a shut beak at {t}");
                }
            }
        }
    }

    /// The loudest moment, in ms, looked at through a window of so many ms.
    fn top(x: &[f32], ms: usize) -> f32 {
        let n = ms * RATE as usize / 1000;
        let at = (0..x.len().saturating_sub(n)).step_by(8).max_by(|&a, &b| {
            let sum = |i: usize| x[i..i + n].iter().map(|v| v * v).sum::<f32>();
            sum(a).total_cmp(&sum(b))
        });
        (at.unwrap() + n / 2) as f32 * 1000.0 / RATE as f32
    }

    /// Its melody, looked for around `hz`: when (s) and how high (semitones above `hz`). Taken from the time between two
    /// rises through zero, once everything above the lowest tone is taken away.
    fn melody(x: &[f32], hz: f32) -> Vec<(f32, f32)> {
        let k = 1.0 - (-TAU * hz / RATE as f32).exp();
        let (mut low, mut last, mut rise) = ([0.0f32; 4], 0.0, None);
        let mut all = vec![];
        for (i, v) in x.iter().enumerate() {
            let mut v = *v;
            for l in &mut low {
                *l += k * (v - *l);
                v = *l;
            }
            if last <= 0.0 && v > 0.0 {
                // Between two samples, or the raster would be heard as steps.
                let at = (i as f32 - v / (v - last)) / RATE as f32;
                all.extend(rise.map(|r: f32| ((at + r) / 2.0, 12.0 * (1.0 / (at - r) / hz).log2())));
                rise = Some(at);
            }
            last = v;
        }
        all
    }

    #[test]
    fn pulled_further_a_duang_rings_longer_and_swings_wider() {
        for (s, hz) in [(Sound::DuangCheek, 330.0), (Sound::DuangBelly, 220.0), (Sound::DuangFoot, 523.0)] {
            let [short, middle, long] = [0.0, 0.5, 1.0].map(|pull| {
                let x = render(&Cue { pull, ..Cue::new(s, 1.0, 1.0) }, 0);
                let heard = x.iter().rposition(|v| v.abs() > 0.05 * peak(&x)).unwrap();
                let mut notes: Vec<f32> = melody(&x[..x.len() * 2 / 3], hz).into_iter().map(|n| n.1).collect();
                notes.sort_by(f32::total_cmp);
                (heard as f32 / RATE as f32, notes[notes.len() - 1 - notes.len() / 20] - notes[notes.len() / 20])
            });
            assert!(middle.0 > 1.1 * short.0 && long.0 > 1.1 * middle.0 && long.0 > 1.5 * short.0, "{s:?} lasts {short:?} {middle:?} {long:?}");
            assert!(middle.1 > short.1 + 1.0 && long.1 > middle.1 + 1.0, "{s:?} swings {short:?} {middle:?} {long:?}");
        }
    }

    /// Turn after turn, for as long as three pixels of it are seen (only its curl goes on for more than a second): is the
    /// note there that belongs to it, and when?
    #[test]
    fn eye_and_ear_count_the_same_wobbles() {
        const DT: f32 = 1e-4;
        let mut count = 0;
        for r in [Region::CheekL, Region::Belly, Region::Head, Region::WingL, Region::Tuft, Region::Butt, Region::FootL, Region::Beak] {
            let crate::soft::Tone { hz, damp } = crate::soft::flesh(r).tone;
            // Low spirits, an ordinary day, happy; let go at rest, snapping back, and poked, so that it jumps out.
            for (hz, damp) in [(hz * 0.8, damp + 0.18), (hz, damp), (hz, damp - 0.03)] {
                for (pull, snap) in [(1.0, 0.0), (0.6, 0.75), (0.0, 1.1)] {
                    // What is seen, reckoned step by step.
                    let (mut x, mut v) = (Vec3::Y, Vec3::Y * (-snap * TAU * hz));
                    let ring = Some(Ring::of(hz, damp, x, v));
                    let (mut seen, mut turns) = (vec![], vec![]);
                    while seen.len() < 20_000 {
                        let before = v.y;
                        v -= (x * (TAU * hz) + v * (2.0 * damp)) * (TAU * hz * DT);
                        x += v * DT;
                        if before * v.y < 0.0 && x.y.abs() * (9.5 + 28.5 * pull) > 3.0 && seen.len() < 10_000 {
                            turns.push(seen.len() as f32 * DT);
                        }
                        seen.push(x.y);
                    }
                    count += turns.len();
                    for up in [0, 2, 4] {
                        let sound = render(&Cue { pull, ring, ..Cue::new(Sound::duang(r), climb(r, up), 1.0) }, up);
                        let heard = melody(&sound, recipe::note(r, up));
                        for &turn in &turns {
                            // Around it the notes go the other way than the flesh. How much alike are the two, `lag` later?
                            let alike = |lag: f32| {
                                let near = heard.iter().filter(|n| (n.0 - lag - turn).abs() < 0.3 / hz && n.0 > lag);
                                let two: Vec<_> = near.map(|n| [-seen[((n.0 - lag) / DT) as usize], n.1]).collect();
                                let mean = [0, 1].map(|i| two.iter().map(|p| p[i]).sum::<f32>() / two.len() as f32);
                                let with = |i: usize, j: usize| two.iter().map(|p| (p[i] - mean[i]) * (p[j] - mean[j])).sum::<f32>();
                                with(0, 1) / (with(0, 0) * with(1, 1)).sqrt()
                            };
                            let lag = (-60..=60).map(|ms| ms as f32 / 1000.0).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
                            let now = (turn * RATE as f32) as usize;
                            let level = peak(&sound[now - 220..now + 220]) / peak(&sound);
                            // The sound card takes its share of the 40 ms that are allowed.
                            assert!(lag.abs() <= 0.02 && alike(lag) > 0.7 && level > 0.02,
                                "{r:?} {hz} Hz {damp}, pull {pull}, {up} up: turns at {turn}, is heard {lag} later, {}, {level}", alike(lag));
                        }
                    }
                }
            }
        }
        assert!(count > 200, "only {count} turns were seen");
    }

    #[test]
    fn again_and_again_it_climbs_five_notes() {
        let at = |r| [0, 1, 2, 3, 4, 5, 6, 7].map(|up| (12.0 * (recipe::note(r, up) / 261.63).log2()).round());
        assert_eq!(at(Region::CheekL), [4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 14.0, 16.0]);
        assert_eq!(at(Region::FootL), [12.0, 14.0, 16.0, 19.0, 21.0, 19.0, 21.0, 19.0]);
        for s in Sound::all() {
            assert_eq!(Cue::new(s, 1.5, 1.0).speed() == 1.0, s.is_flesh(), "{s:?}");
        }
    }

    #[test]
    fn a_throat_gets_tired_and_recovers() {
        // How loud, how dull are the last ten of so many quacks, and how many of them are heard?
        let go = |throat: &mut Throat, s: Sound, n: u32, from: f64, every: f64| {
            let mut last = vec![];
            for i in 0..n {
                let mut cues = vec![Cue::new(s, 1.0, 1.0)];
                throat.tire(&mut cues, from + i as f64 * every);
                last.extend(cues.pop().filter(|_| i + 10 >= n));
            }
            last
        };
        let mut throat = Throat::default();
        let fresh = Cue::new(Sound::Quack, 1.0, 1.0);
        assert_eq!(go(&mut throat, Sound::Quack, 4, 0.0, 1.5), [fresh; 4]);
        let tired = go(&mut throat, Sound::Quack, 40, 10.0, 0.25);
        assert!((3..=8).contains(&tired.len()), "{} of ten", tired.len());
        assert!(tired.iter().all(|c| (c.gain - level::db(-9.0)).abs() < 0.01 && c.dull > 0.54 && c.special()));
        let flesh = go(&mut throat, Sound::DuangCheek, 40, 20.0, 0.25);
        assert!(flesh.len() == 10 && flesh.iter().all(|c| (c.gain - level::db(-6.0)).abs() < 0.01 && c.dull == 0.0));
        assert_eq!(go(&mut throat, Sound::Quack, 1, 60.0, 0.0), [fresh]);
        // Duller, not only quieter: less of what makes a quack sharp.
        let sharp = |x: Vec<f32>| {
            let step = |v: &[f32]| v.iter().map(|v| v * v).sum::<f32>();
            step(&x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / step(&x)
        };
        assert!(sharp(render(&tired[0], 0)) < 0.7 * sharp(render(&fresh, 0)));
    }

    #[test]
    fn what_lies_ready_fits_into_six_megabytes() {
        let size = |s| length(s) * RATE as f32 * 4.0 / 1e6;
        let kept: f32 = Sound::all().map(|s| size(s) * keep(s) as f32).sum();
        let once = Sound::all().filter(|&s| keep(s) == 0).map(size).fold(0.0, f32::max);
        assert!(kept + once < 6.0, "{kept} MB and {once} MB");
    }

    #[test]
    fn no_tune_is_cut_off() {
        for s in [Sound::Ding, Sound::Fanfare, Sound::Lullaby, Sound::Morning, Sound::Farewell, Sound::Return, Sound::Midnight] {
            let x = make(s, 0);
            let last = peak(&x[x.len() - RATE as usize / 20..]);
            assert!(last < 0.02 * peak(&x), "{s:?} still rings when it ends: {last}");
        }
    }

    #[test]
    fn games_can_count_on_the_rope() {
        for take in 0..12 {
            let (air, ground) = (top(&make(Sound::Whoosh, take), 40), top(&make(Sound::Tick, take), 2));
            assert!((air - 90.0).abs() < 20.0, "whoosh {take}: {air} ms");
            assert!(ground < 4.0, "tick {take}: {ground} ms");
        }
    }
}
