//! What every sound is made of. A line here is a sound; change a number, look at `studio sounds`, listen.
use super::layer::{Again, Bands, Layer, Source::*, PLAIN};
use super::Sound::{self, *};
use super::{Cue, Ring};
use crate::rig::Region;
use crate::soft::flesh;
use crate::util::lerp;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// GAGA has three voices to choose from, and comes with this one: 0 wild, 1 round, 2 small. Everything it says goes along;
/// nothing else has to be changed. Listen to them: docs/quack, or the page with ?pick behind its address.
const WHICH: usize = 0;
const VOICES: [Layer; 3] = [WILD, ROUND, SMALL];
/// What it says is written down for the wild one; `recipe` lets the others say it.
const VOICE: Layer = WILD;
static NOW: AtomicUsize = AtomicUsize::new(WHICH);

/// For whoever offers the choice: from now on it speaks like that.
pub fn speak(voice: usize) {
    NOW.store(voice.min(VOICES.len() - 1), Relaxed);
}
/// So many semitones higher than written.
pub fn up() -> f32 {
    [0.0, 0.0, 3.0][NOW.load(Relaxed)]
}
/// Whatever a layer of its voice has straight from the wild one, it has from the other instead.
fn recast(l: &mut Layer, to: &Layer) {
    macro_rules! own {
        ($($part:ident)*) => { $(if l.$part == WILD.$part { l.$part = to.$part })* };
    }
    // (Whatever has breath in it is its voice.)
    if l.breath > 0.0 {
        own!(len fall bend bands rasp breath);
    }
}

/// What it is made of is measured on wild mallards: a rough reed (every second pulse has a third of the strength, so there
/// is as much between its harmonics as on them), much breath, and a throat that rings strongest at 2 kHz. Its own are the
/// melody, up and over like an arch, and the beak that claps open with it: "gah", not a horn's "baah".
const WILD: Layer = Layer {
    from: Reed(0.3), len: 205.0, rise: 10.0, fall: 70.0, hz: 440.0, bend: &[(0.0, -6.0), (0.3, 0.8), (0.7, 0.0), (1.0, -5.0)],
    bands: &[(700.0, 1.2, -0.2), (2000.0, 5.0, -1.0), (2900.0, 4.0, 0.35), (4700.0, 1.5, 0.1)],
    open: &[(0.0, 0.25), (0.2, 1.0), (0.65, 1.0), (1.0, 0.4)], beak: true, rasp: 0.68, breath: 0.42, ..PLAIN
};
/// Less rough, less breath, more chest: a duck from a cartoon.
const ROUND: Layer = Layer {
    bend: &[(0.0, -7.0), (0.3, 1.0), (1.0, -5.0)], bands: &[(520.0, 1.2, -0.12), (1050.0, 3.0, 0.25), (2000.0, 5.0, -1.0), (2900.0, 4.0, 0.35)],
    rasp: 0.48, breath: 0.28, ..WILD
};
/// A young one: a smaller throat, a higher and shorter "gah!" that tips over at its end.
const SMALL: Layer = Layer {
    len: 175.0, fall: 60.0, bend: &[(0.0, -7.0), (0.25, 1.5), (0.6, 0.5), (1.0, -7.0)],
    bands: &[(850.0, 1.4, -0.25), (1500.0, 3.0, 0.35), (2350.0, 4.0, -1.0), (3300.0, 4.0, 0.3)], rasp: 0.55, breath: 0.36, ..WILD
};
const TONE: Layer = Layer { from: Tone(1.0, 0.0, 0.0), ..PLAIN };
/// The same throat relaxed and wide: "aah".
const AH: Bands = &[(750.0, 2.5, 1.0), (1250.0, 3.0, -0.6), (2000.0, 5.0, 0.5), (2900.0, 4.0, -0.2)];
/// Something wet and soft: narrow, so that single drops can be heard in it.
const WET: Bands = &[(1050.0, 8.0, 1.0), (1950.0, 9.0, 0.9), (3000.0, 8.0, 0.4)];
/// Something dry that breaks, heard from inside a mouth.
const CRISP: Bands = &[(1200.0, 1.3, 1.0), (2400.0, 1.4, 0.8), (4200.0, 2.0, 0.25), (520.0, 1.2, 0.6)];
/// Something large and soft that air is pressed out of.
const PILLOW: Bands = &[(420.0, 0.7, 1.0), (1100.0, 0.8, 0.6), (2600.0, 1.0, 0.3)];
/// Much soft stuff that something heavy falls on.
const MATTRESS: Bands = &[(330.0, 0.7, 1.0), (900.0, 0.8, 0.55), (2100.0, 1.0, 0.2)];
/// Something thin and hard that breaks; something small and hard that hits the desk; paper; a flat piece of wood.
const SHELL: Bands = &[(2500.0, 3.0, 1.0), (1500.0, 3.0, 0.7), (4000.0, 4.0, 0.2)];
const GRIT: Bands = &[(2300.0, 3.0, 1.0), (1350.0, 3.0, 0.8), (3700.0, 3.0, 0.2)];
const PAPER: Bands = &[(2800.0, 0.8, 1.0), (5300.0, 1.0, 0.3), (1400.0, 1.0, 0.4)];
const FLAT: Bands = &[(950.0, 0.9, 1.0), (2100.0, 1.0, 0.7), (3400.0, 1.5, 0.2)];
/// The "ua" in duang.
const UA: Bands = &[(520.0, 3.0, 1.0), (1300.0, 5.0, -0.6), (2500.0, 6.0, 0.25)];

/// Loudness (dB, the loudest tenth of a second; the big quack is the loudest of all), how far takes differ in
/// pitch (semitones), and the layers.
pub fn recipe(c: &Cue) -> (f32, f32, Vec<Layer>) {
    let (level, loose, mut layers) = written(c);
    let to = &VOICES[NOW.load(Relaxed)];
    layers.iter_mut().for_each(|l| recast(l, to));
    (level, loose, layers)
}
fn written(c: &Cue) -> (f32, f32, Vec<Layer>) {
    macro_rules! of {
        ($db:expr, $loose:expr, $($l:expr),+ $(,)?) => { ($db, $loose, const { &[$($l),+] }.to_vec()) };
    }
    match c.sound {
        Quack => of!(-24.0, 0.6,
            Layer { at: 5.0, ..VOICE },
            Layer { len: 14.0, rise: 1.0, fall: 11.0, bands: &[(1500.0, 2.0, 1.0)], db: -19.0, ..PLAIN }),
        Ga => of!(-25.0, 0.5, Layer {
            len: 115.0, rise: 6.0, fall: 42.0, hz: 466.0, bend: &[(0.0, -5.0), (0.35, 0.5), (1.0, -3.0)],
            open: &[(0.0, 0.3), (0.25, 1.0), (1.0, 0.5)], ..VOICE }),
        // "Gah?!" It goes up, and the beak stays open.
        Surprise => of!(-25.0, 0.6, Layer {
            len: 200.0, rise: 4.0, fall: 28.0, bend: &[(0.0, -6.0), (0.2, 0.5), (0.5, 1.0), (0.85, 5.0), (1.0, 4.5)],
            open: &[(0.0, 0.4), (0.15, 1.0), (1.0, 0.95)], ..VOICE }),
        // A long one that sinks and trembles, and a small sob after it.
        Wronged => of!(-27.0, 0.4,
            Layer {
                len: 390.0, rise: 40.0, fall: 130.0, hz: 415.0, bend: &[(0.0, -1.0), (0.18, 2.0), (0.5, 0.0), (1.0, -6.0)],
                wobble: (Ring::steady(7.0), 0.5, 0.06), open: &[(0.0, 0.2), (0.2, 0.75), (0.6, 0.5), (1.0, 0.15)], rasp: 0.5, ..VOICE },
            Layer {
                at: 435.0, len: 170.0, rise: 14.0, fall: 100.0, hz: 370.0, bend: &[(0.0, -4.0), (0.25, 1.0), (1.0, -6.0)],
                open: &[(0.0, 0.15), (0.3, 0.45), (1.0, 0.05)], rasp: 0.5, db: -5.0, ..VOICE }),
        // "Mm-MMM!": the beak is held shut, so only what gets through the cheeks is left. It strains upwards.
        Muffled => of!(-29.0, 0.6,
            Layer {
                len: 120.0, rise: 14.0, fall: 45.0, hz: 392.0, bend: &[(0.0, -5.0), (0.4, 0.0), (1.0, -3.0)],
                open: &[(0.0, 0.03), (0.4, 0.18), (1.0, 0.03)], beak: false, db: -3.0, ..VOICE },
            Layer {
                at: 145.0, len: 215.0, rise: 16.0, fall: 80.0, hz: 440.0, bend: &[(0.0, -6.0), (0.3, 1.0), (0.6, 2.5), (1.0, -4.0)],
                open: &[(0.0, 0.03), (0.5, 0.25), (1.0, 0.03)], beak: false, ..VOICE }),
        // Let go again: the air that had piled up, then everything it had wanted to say.
        Burst => of!(-25.0, 0.6,
            Layer { len: 30.0, rise: 4.0, fall: 20.0, fade: 9.0, bands: &[(700.0, 1.2, 1.0), (1700.0, 1.4, 0.7)], db: -12.0, ..PLAIN },
            Layer {
                len: 275.0, rise: 9.0, fall: 90.0, bend: &[(0.0, -9.0), (0.14, 2.0), (0.5, 1.0), (1.0, -5.0)],
                open: &[(0.0, 0.2), (0.1, 1.0), (0.75, 1.0), (1.0, 0.4)], ..VOICE }),
        // "Ga-gaaah~": a run-up, then a long one that swells, struts, and is held for all to hear.
        Proud => of!(-25.0, 0.5,
            Layer {
                len: 80.0, rise: 6.0, fall: 30.0, hz: 392.0, bend: &[(0.0, -5.0), (0.4, 0.0), (1.0, -2.0)],
                open: &[(0.0, 0.3), (0.35, 0.9), (1.0, 0.4)], db: -4.0, ..VOICE },
            Layer {
                at: 105.0, len: 370.0, rise: 14.0, fall: 110.0, hz: 440.0, bend: &[(0.0, -6.0), (0.18, 0.0), (0.55, 2.5), (0.8, 1.5), (1.0, -3.0)],
                wobble: (Ring::steady(6.5), 0.45, 0.07), open: &[(0.0, 0.3), (0.2, 0.85), (0.55, 0.95), (1.0, 0.4)], ..VOICE }),
        // A duck that laughs: the first is the biggest, each one after it lower, shorter and sooner.
        Gagaga => of!(-25.0, 0.6,
            Layer { hz: 494.0, len: 190.0, fall: 60.0, ..VOICE },
            Layer { at: 205.0, hz: 466.0, len: 150.0, fall: 50.0, rise: 7.0, db: -2.0, ..VOICE },
            Layer { at: 370.0, hz: 440.0, len: 120.0, fall: 45.0, rise: 6.0, db: -3.5, ..VOICE },
            Layer { at: 510.0, hz: 415.0, len: 105.0, fall: 40.0, rise: 6.0, db: -5.0, ..VOICE },
            Layer { at: 635.0, hz: 384.0, len: 110.0, fall: 60.0, rise: 6.0, db: -8.0, ..VOICE }),
        Whisper => of!(-34.0, 0.6, Layer {
            rise: 18.0, fall: 90.0, open: &[(0.0, 0.15), (0.25, 0.7), (1.0, 0.2)], rasp: 0.0, breath: 0.75, ..VOICE }),
        // Its own name, mumbled: GA-ga, GA-ga, GA-ga. Rougher or lower, it would be a frog.
        Chuckle => of!(-31.0, 0.8,
            Layer {
                len: 70.0, rise: 8.0, fall: 32.0, hz: 392.0, bend: &[(0.0, -4.0), (0.35, 0.5), (1.0, -3.0)],
                open: &[(0.0, 0.3), (0.35, 0.8), (1.0, 0.3)], rasp: 0.4, breath: 0.33, again: Again(3, 210.0, 10.0, 0.5, -0.4), ..VOICE },
            Layer {
                at: 100.0, len: 58.0, rise: 7.0, fall: 28.0, hz: 440.0, bend: &[(0.0, -4.0), (0.35, 0.5), (1.0, -3.0)],
                open: &[(0.0, 0.3), (0.35, 0.65), (1.0, 0.3)], rasp: 0.4, breath: 0.33, db: -1.5, again: Again(3, 210.0, 10.0, 0.2, -0.4), ..VOICE }),
        Peep => of!(-34.0, 1.0, Layer {
            from: Tone(1.0, 0.3, 0.0), len: 110.0, rise: 9.0, fall: 45.0, hz: 2200.0, bend: &[(0.0, -3.0), (0.25, 3.0), (1.0, -7.0)],
            beak: true, open: &[(0.0, 0.3), (0.4, 0.8), (1.0, 0.3)], ..TONE }),

        DuangCheek => (-27.5, 0.4, duang(c, Region::CheekL, -8.0)),
        DuangBelly => (-27.0, 0.4, duang(c, Region::Belly, -9.0)),
        DuangHead => (-27.5, 0.4, duang(c, Region::Head, -10.0)),
        DuangWing => (-28.5, 0.4, duang(c, Region::WingL, -8.0)),
        DuangTail => (-29.5, 0.4, duang(c, Region::Butt, -8.0)),
        DuangFoot => (-30.5, 0.4, duang(c, Region::FootL, -8.0)),
        Stretch => (-37.0, 0.3, stretch(c)),

        // "Pu-ji": a wet sponge pressed. A soft push; then what is in it, drop after drop, squeezed out through ever smaller
        // holes, so that it gets higher, and squeaks; and the flesh itself, rising to where `Stretch` goes on. That one is a
        // clean tone: a rough low one under wet noise is heard as a fart.
        SquishIn => of!(-33.0, 0.8,
            Layer { len: 45.0, rise: 5.0, fall: 28.0, fade: 16.0, bands: &[(600.0, 1.5, 1.0), (1200.0, 2.0, 0.5)], db: -8.0, ..PLAIN },
            Layer {
                from: Grain(750.0), at: 24.0, len: 120.0, rise: 18.0, fall: 45.0, bands: WET, bend: &[(0.0, -7.0), (0.6, 4.0), (1.0, 6.0)], ..PLAIN },
            Layer {
                from: Tone(2.0, 0.15, 0.0), at: 8.0, len: 135.0, rise: 20.0, fall: 45.0, hz: 330.0, bend: &[(0.0, -8.0), (1.0, 1.0)], db: -8.0, ..TONE },
            Layer {
                from: Tone(1.0, 0.4, 0.0), at: 34.0, len: 100.0, rise: 24.0, fall: 42.0, hz: 1300.0, bend: &[(0.0, -5.0), (0.6, 3.0), (1.0, 5.0)],
                db: -11.0, ..TONE }),
        // Backwards: it sucks itself full, and comes off the fingers with a smack.
        SquishOut => of!(-34.0, 0.8,
            Layer {
                from: Grain(750.0), len: 115.0, rise: 16.0, fall: 50.0, bands: WET, bend: &[(0.0, 5.0), (0.5, -3.0), (1.0, -7.0)], ..PLAIN },
            Layer {
                from: Tone(2.0, 0.15, 0.0), len: 115.0, rise: 14.0, fall: 45.0, hz: 330.0, bend: &[(0.0, 1.0), (1.0, -8.0)], db: -7.0, ..TONE },
            Layer { at: 112.0, len: 34.0, rise: 1.5, fall: 14.0, fade: 11.0, hz: 520.0, bend: &[(0.0, 0.0), (1.0, 11.0)], db: -4.0, ..TONE }),
        Squeak => of!(-33.0, 1.0, Layer {
            from: Tone(3.0, 0.35, 0.0), len: 95.0, rise: 7.0, fall: 35.0, hz: 1180.0, bend: &[(0.0, -4.0), (0.25, 1.0), (0.7, 2.0), (1.0, -3.0)],
            open: &[(0.0, 0.5)], ..TONE }),
        // The smaller a bubble gets, the higher it sings.
        Pop => of!(-29.0, 1.5,
            Layer { len: 62.0, rise: 2.0, fall: 16.0, fade: 24.0, hz: 420.0, bend: &[(0.0, 0.0), (1.0, 16.0)], ..TONE },
            Layer { len: 6.0, rise: 0.5, fall: 2.0, fade: 1.3, bands: &[(1800.0, 1.2, 1.0)], db: -14.0, ..PLAIN }),
        // "Pfff": it snorts. No bang when the lips part: a jet of air that loses its speed, and with it its height.
        Puff => of!(-32.0, 1.2, Layer {
            len: 240.0, rise: 12.0, fall: 165.0, bands: &[(1500.0, 1.2, 1.0), (2900.0, 1.4, 0.5), (620.0, 1.5, 0.6)],
            bend: &[(0.0, -2.0), (0.12, 4.0), (1.0, -10.0)], ..PLAIN }),
        // "Pu-leng, pu-leng": two beats of a short wing. The air it pushes (low), the feathers that brush along (high), and
        // their tips fluttering on the way up. Air has no edge: every hump is as soft in front as behind.
        Flap => of!(-30.0, 1.0,
            Layer {
                len: 100.0, rise: 42.0, fall: 52.0, bands: &[(420.0, 1.2, 1.0), (850.0, 1.2, 0.7)], bend: &[(0.0, -6.0), (0.4, 4.0), (1.0, -6.0)],
                again: Again(2, 175.0, 8.0, 0.5, -1.0), ..PLAIN },
            Layer {
                at: 8.0, len: 85.0, rise: 36.0, fall: 44.0, bands: &[(1700.0, 0.9, 1.0), (3300.0, 1.0, 0.4)], bend: &[(0.0, -6.0), (0.45, 3.0), (1.0, -5.0)],
                db: -4.0, again: Again(2, 175.0, 8.0, 0.5, -1.0), ..PLAIN },
            Layer {
                at: 84.0, len: 90.0, rise: 16.0, fall: 55.0, bands: &[(1500.0, 1.2, 1.0), (3000.0, 1.2, 0.4)], flutter: [40.0, 0.7], db: -8.0,
                again: Again(2, 175.0, 8.0, 0.5, -1.0), ..PLAIN }),
        // "Pa-da": the web claps down flat, the toes come after it, and the wet skin unsticks.
        Step => of!(-35.0, 1.0,
            Layer { len: 60.0, rise: 3.0, fall: 36.0, fade: 14.0, bands: &[(700.0, 1.1, 1.0), (1500.0, 1.2, 0.6), (3000.0, 1.5, 0.2)], ..PLAIN },
            Layer { from: Tone(1.0, 0.7, 0.0), len: 50.0, rise: 3.0, fall: 20.0, fade: 12.0, hz: 230.0, bend: &[(0.0, 4.0), (1.0, -5.0)], db: -6.0, ..TONE },
            Layer { at: 56.0, len: 40.0, rise: 6.0, fall: 24.0, fade: 11.0, bands: &[(900.0, 1.3, 1.0), (1800.0, 1.5, 0.4)], db: -8.0, ..PLAIN },
            Layer { from: Grain(900.0), at: 44.0, len: 60.0, rise: 14.0, fall: 30.0, bands: WET, db: -10.0, ..PLAIN }),
        // A lump of dough dropped on the floor. Nothing strikes, it spreads: so it takes its time to begin, and nothing in it
        // rings (that would be a knock). The air it presses out from under the belly, broad, and duller as it goes; a little
        // weight, rough, or small speakers would find nothing of it; and the rest of it that comes down a moment later.
        Thud => of!(-28.0, 1.0,
            Layer { len: 190.0, rise: 22.0, fall: 140.0, fade: 48.0, bands: PILLOW, bend: &[(0.0, 6.0), (1.0, -9.0)], ..PLAIN },
            Layer {
                from: Tone(1.0, 1.2, 50.0), len: 120.0, rise: 14.0, fall: 80.0, fade: 36.0, hz: 150.0, bend: &[(0.0, -6.0), (0.25, 7.0), (1.0, -3.0)],
                db: -6.0, ..TONE },
            Layer {
                at: 130.0, len: 140.0, rise: 30.0, fall: 100.0, fade: 36.0, bands: PILLOW, bend: &[(0.0, 6.0), (1.0, -9.0)], db: -10.0, ..PLAIN }),
        Slide => of!(-31.0, 1.0, Layer {
            from: Tone(2.0, 0.3, 0.0), len: 320.0, rise: 15.0, fall: 60.0, hz: 1100.0, bend: &[(0.0, 0.0), (0.15, 1.0), (1.0, -18.0)],
            breath: 0.12, ..TONE }),
        // "Frrrrp": loose plumage swung to and fro, faster and faster, then running down. It only ripples; if it fell
        // silent in between, it would be a machine gun.
        Shake => of!(-31.0, 1.0, Layer {
            len: 720.0, rise: 120.0, fall: 300.0, bands: &[(2500.0, 0.8, 1.0), (4300.0, 0.9, 0.45), (1300.0, 1.0, 0.7)],
            bend: &[(0.0, -5.0), (0.35, 3.0), (0.55, 2.0), (1.0, -8.0)], flutter: [18.0, 0.55], ..PLAIN }),

        // "A - ah - TSHOO!" It bursts out 0.43 s after the start.
        Sneeze => of!(-27.0, 0.6,
            Layer {
                len: 130.0, rise: 50.0, fall: 30.0, hz: 420.0, bend: &[(0.0, 0.0), (1.0, 4.0)], open: &[(0.0, 0.3), (1.0, 0.8)],
                bands: AH, rasp: 0.08, breath: 0.5, db: -10.0, ..VOICE },
            Layer {
                at: 190.0, len: 130.0, rise: 40.0, fall: 25.0, hz: 500.0, bend: &[(0.0, 0.0), (1.0, 4.0)], open: &[(0.0, 0.4), (1.0, 1.0)],
                bands: AH, rasp: 0.08, breath: 0.5, db: -7.0, ..VOICE },
            Layer {
                at: 430.0, len: 230.0, rise: 4.0, fall: 170.0, fade: 90.0, bands: &[(3200.0, 1.5, 1.0), (1700.0, 1.5, 0.6)],
                bend: &[(0.0, 1.0), (1.0, -7.0)], ..PLAIN },
            Layer {
                at: 440.0, len: 210.0, rise: 8.0, fall: 150.0, hz: 560.0, bend: &[(0.0, 4.0), (1.0, -10.0)],
                open: &[(0.0, 0.5), (0.2, 0.8), (1.0, 0.2)], bands: AH, rasp: 0.08, breath: 0.5, db: -3.0, ..VOICE }),
        // "Hhh - aAAaaoooh, nya": breath going in while the beak opens; the voice is highest right at the start, sinks for
        // a whole second as the beak closes over it ("oh"), and more and more of it is only breath; then a smack. Hiss that
        // climbs is a zipper, and a bright buzz that sinks is something worse: so the breath keeps still, the voice is round.
        Yawn => of!(-31.0, 0.6,
            Layer {
                len: 560.0, rise: 330.0, fall: 160.0, bands: &[(900.0, 0.9, 1.0), (2300.0, 1.0, 0.6)], bend: &[(0.0, -2.0), (1.0, 1.0)],
                open: &[(0.0, 0.2), (0.8, 0.9), (1.0, 1.0)], beak: true, db: -13.0, ..PLAIN },
            Layer {
                from: Reed(1.3), at: 520.0, len: 1130.0, rise: 80.0, fall: 700.0, hz: 392.0, bend: &[(0.0, -2.0), (0.16, 3.5), (0.45, 1.0), (1.0, -6.0)],
                wobble: (Ring::steady(4.6), 0.3, 0.0), open: &[(0.0, 0.8), (0.14, 1.0), (0.45, 0.6), (1.0, 0.02)],
                bands: &[(560.0, 2.0, 1.0), (980.0, 3.0, 0.7), (2300.0, 4.0, 0.2)], rasp: 0.0, breath: 0.25, ..VOICE },
            Layer {
                at: 540.0, len: 1130.0, rise: 200.0, fall: 750.0, bands: &[(800.0, 1.4, 1.0), (1500.0, 1.6, 0.5)], bend: &[(0.0, 4.0), (1.0, -9.0)],
                db: -14.0, ..PLAIN },
            Layer { from: Grain(900.0), at: 1690.0, len: 80.0, rise: 12.0, fall: 40.0, bands: WET, bend: &[(0.0, -5.0), (0.6, 4.0)], db: -11.0, ..PLAIN }),
        // In: a slack throat rattles, slowly enough to count, like a cat's purr: even and dull, or it would be a rude noise.
        // Out: breath, and a thin whistle.
        Snore => of!(-35.0, 0.5,
            Layer {
                from: Reed(5.5), len: 1400.0, rise: 560.0, fall: 420.0, hz: 26.0, bend: &[(0.0, -3.0), (0.7, 3.0), (1.0, 0.0)],
                bands: &[(380.0, 2.0, 1.0), (900.0, 3.0, 0.5), (1900.0, 4.0, 0.2)], open: &[(0.0, 0.3), (0.7, 0.7), (1.0, 0.3)],
                rasp: 0.0, breath: 0.15, ..VOICE },
            Layer {
                at: 2000.0, len: 1500.0, rise: 300.0, fall: 950.0, bands: &[(900.0, 1.4, 1.0), (1900.0, 2.0, 0.3)], bend: &[(0.0, 2.0), (1.0, -5.0)],
                open: &[(0.0, 0.4), (0.3, 0.6), (1.0, 0.2)], beak: true, db: -4.0, ..PLAIN },
            Layer {
                at: 2060.0, len: 1200.0, rise: 320.0, fall: 650.0, hz: 830.0, bend: &[(0.0, 1.0), (1.0, -5.0)], wobble: (Ring::steady(5.0), 0.25, 0.0),
                db: -7.0, ..TONE }),
        Hum => of!(-34.0, 0.0, Layer {
            from: Reed(0.9), len: 240.0, rise: 28.0, fall: 80.0, hz: 523.25, bend: &[(0.0, -1.0), (0.2, 0.0)], wobble: (Ring::steady(5.5), 0.22, 0.0),
            bands: &[(500.0, 1.5, 1.0), (1100.0, 4.0, -0.25), (2100.0, 5.0, 0.12)], open: &[(0.0, 0.12)], rasp: 0.0, breath: 0.06, ..VOICE }),
        // "Haaah...": a breath in, and out it goes, all of it, voice and air together, sinking while the beak falls shut.
        Sigh => of!(-32.0, 0.5,
            Layer {
                len: 250.0, rise: 170.0, fall: 60.0, bands: &[(1100.0, 0.8, 1.0), (2600.0, 0.9, 0.6)], bend: &[(0.0, -1.0), (1.0, 1.0)],
                db: -14.0, ..PLAIN },
            Layer {
                from: Tone(1.0, 1.2, 0.0), at: 295.0, len: 640.0, rise: 55.0, fall: 470.0, hz: 370.0,
                bend: &[(0.0, 0.0), (0.12, 3.0), (0.5, -2.0), (1.0, -9.0)], open: &[(0.0, 0.6), (0.15, 0.85), (0.5, 0.5), (1.0, 0.05)],
                bands: AH, beak: true, breath: 0.2, ..TONE },
            Layer {
                at: 285.0, len: 780.0, rise: 45.0, fall: 640.0, bands: &[(800.0, 1.3, 1.0), (1350.0, 1.5, 0.7), (2800.0, 1.6, 0.3)],
                bend: &[(0.0, 0.0), (1.0, -3.0)], open: &[(0.0, 0.7), (0.15, 0.85), (0.5, 0.45), (1.0, 0.05)], db: -14.0, ..PLAIN }),
        // In through the nose, cut off short, twice.
        Sniff => of!(-34.0, 1.0, Layer {
            len: 130.0, rise: 70.0, fall: 14.0, bands: &[(1100.0, 3.0, 1.0), (2300.0, 4.0, 0.8), (3700.0, 4.0, 0.4)],
            bend: &[(0.0, -2.0), (1.0, 3.0)], again: Again(2, 190.0, 12.0, 1.0, -1.0), ..PLAIN }),

        // "Tok-tok-tok": a small hard beak in a wooden bowl. The bowl's two notes, the beak's tick, the grains that jump.
        Nibble => of!(-35.0, 1.0,
            Layer {
                len: 40.0, rise: 1.0, fall: 18.0, fade: 7.0, hz: 760.0, bend: &[(0.0, 2.0), (0.3, 0.0)], again: Again(6, 92.0, 10.0, 0.5, 0.3), ..TONE },
            Layer { len: 24.0, rise: 0.8, fall: 10.0, fade: 3.5, hz: 1910.0, db: -7.0, again: Again(6, 92.0, 10.0, 0.5, 0.3), ..TONE },
            Layer {
                len: 12.0, rise: 0.7, fall: 6.0, fade: 2.5, bands: &[(2500.0, 3.0, 1.0), (1250.0, 3.0, 0.8)], db: -5.0,
                again: Again(6, 92.0, 10.0, 0.5, 0.3), ..PLAIN },
            Layer {
                from: Grain(400.0), at: 12.0, len: 55.0, rise: 5.0, fall: 40.0, bands: &[(3300.0, 3.0, 1.0), (2100.0, 3.0, 0.7)], db: -12.0,
                again: Again(6, 92.0, 10.0, 0.0, 0.0), ..PLAIN }),
        // "Ka-chaaa": something crisp gives way. It is made of single cracks, more than a thousand a second and no two alike:
        // the bite, then the chewing of it without a gap (two clacks with silence between are a camera), then crumbs.
        Crunch => of!(-33.0, 1.2,
            Layer { from: Grain(1800.0), len: 50.0, rise: 1.0, fall: 14.0, bands: CRISP, ..PLAIN },
            Layer {
                from: Grain(1500.0), len: 240.0, rise: 2.0, fall: 150.0, bands: CRISP, bend: &[(0.0, 1.0), (0.2, -4.0), (0.45, 3.0), (1.0, -5.0)],
                db: -2.0, ..PLAIN },
            Layer { from: Grain(120.0), at: 200.0, len: 130.0, rise: 5.0, fall: 90.0, bands: &[(2600.0, 3.0, 1.0), (1500.0, 3.0, 0.6)], db: -9.0, ..PLAIN }),
        // "Ba-ji": eating with the mouth open. It comes unstuck (a hollow that opens, so it rises, with breath in it), then
        // what is in it is squeezed: drops, and a thin wet squeak.
        Chew => of!(-33.0, 1.2,
            Layer {
                from: Tone(1.0, 0.7, 0.0), len: 52.0, rise: 3.0, fall: 22.0, fade: 24.0, hz: 330.0, bend: &[(0.0, 0.0), (1.0, 14.0)], ..TONE },
            Layer {
                len: 50.0, rise: 1.5, fall: 26.0, fade: 20.0, bands: &[(900.0, 3.0, 1.0), (1700.0, 4.0, 0.7)], bend: &[(0.0, -6.0), (1.0, 7.0)],
                db: -5.0, ..PLAIN },
            Layer {
                from: Grain(1000.0), at: 78.0, len: 115.0, rise: 24.0, fall: 55.0, bands: &[(1500.0, 6.0, 1.0), (2600.0, 7.0, 0.8), (700.0, 4.0, 0.5)],
                bend: &[(0.0, -6.0), (0.5, 4.0), (1.0, 0.0)], db: 1.0, ..PLAIN },
            Layer {
                from: Tone(2.0, 0.4, 0.0), at: 84.0, len: 85.0, rise: 24.0, fall: 40.0, hz: 880.0, bend: &[(0.0, -6.0), (0.6, 4.0), (1.0, 2.0)],
                db: -7.0, ..TONE }),
        // "Gu-dong": the throat lifts, a big drop falls, and two bubbles come up.
        Gulp => of!(-30.0, 0.8,
            Layer {
                from: Tone(1.0, 1.1, 0.0), len: 78.0, rise: 8.0, fall: 30.0, hz: 215.0, bend: &[(0.0, -1.0), (1.0, 8.0)], db: -4.0, ..TONE },
            Layer { at: 112.0, len: 16.0, rise: 1.0, fall: 8.0, fade: 5.0, bands: &[(950.0, 2.0, 1.0)], db: -13.0, ..PLAIN },
            Layer {
                from: Tone(1.0, 1.5, 70.0), at: 114.0, len: 170.0, rise: 4.0, fall: 80.0, fade: 60.0, hz: 185.0,
                bend: &[(0.0, 11.0), (0.35, 2.0), (1.0, -2.0)], ..TONE },
            Layer {
                at: 250.0, len: 32.0, rise: 2.0, fall: 14.0, fade: 13.0, hz: 520.0, bend: &[(0.0, 0.0), (1.0, 9.0)], db: -13.0,
                again: Again(2, 48.0, 12.0, 3.0, -3.0), ..TONE }),

        // Loudest where it stops rising: games count on it.
        Whoosh => of!(-34.0, 1.0, Layer {
            len: 185.0, rise: 90.0, fall: 95.0, bands: &[(720.0, 1.8, 1.0), (1600.0, 1.6, 0.5)], bend: &[(0.0, -9.0), (0.486, 6.0), (1.0, -9.0)],
            open: &[(0.0, 0.65)], ..PLAIN }),
        Tick => of!(-36.0, 1.0, Layer {
            len: 70.0, rise: 0.7, fall: 35.0, fade: 9.0, bands: &[(1300.0, 0.9, 1.0), (2800.0, 0.9, 0.7), (600.0, 1.0, 0.5)], open: &[(0.0, 0.85)], ..PLAIN }),
        // The rope twangs, and three quick feet do not save it.
        Trip => of!(-29.0, 0.8,
            Layer {
                from: Tone(2.0, 2.6, 90.0), len: 260.0, rise: 2.0, fall: 90.0, fade: 90.0, hz: 262.0, bend: &[(0.0, 4.0), (0.2, 0.0), (1.0, 2.0)],
                wobble: (Ring { hz: 13.0, damp: 0.10, snap: 0.0 }, 2.5, 0.0), ..TONE },
            Layer {
                at: 95.0, len: 40.0, rise: 1.5, fall: 18.0, fade: 9.0, bands: &[(500.0, 1.0, 1.0), (1400.0, 1.0, 0.7)], open: &[(0.0, 0.7)],
                db: -6.0, again: Again(3, 78.0, 6.0, 2.0, 1.0), ..PLAIN }),
        // A hollow head, and a spring in it.
        Bonk => of!(-28.0, 0.4,
            Layer {
                from: Tone(2.0, 2.2, 60.0), len: 300.0, rise: 1.5, fall: 110.0, fade: 75.0, hz: 330.0, bend: &[(0.0, -3.0), (0.12, 5.0), (1.0, 8.0)],
                wobble: (Ring { hz: 15.0, damp: 0.10, snap: 0.0 }, 1.6, 0.0), ..TONE },
            Layer { len: 60.0, rise: 1.0, fall: 25.0, fade: 14.0, hz: 700.0, bend: &[(0.0, 2.0), (1.0, 0.0)], db: -4.0, ..TONE },
            Layer { len: 12.0, rise: 0.7, fall: 5.0, fade: 4.0, bands: &[(900.0, 1.5, 1.0), (2200.0, 1.5, 0.5)], db: -9.0, ..PLAIN }),

        // A quilt pulled up in three strokes: the faster the hand, the louder and the brighter.
        Rustle => of!(-36.0, 1.5,
            Layer {
                len: 175.0, rise: 72.0, fall: 88.0, bands: &[(1100.0, 0.6, 1.0), (2600.0, 0.7, 0.6), (450.0, 0.8, 0.5)],
                bend: &[(0.0, -7.0), (0.45, 4.0), (1.0, -8.0)], again: Again(3, 145.0, 40.0, -1.0, -2.0), ..PLAIN },
            Layer {
                from: Grain(1200.0), len: 175.0, rise: 72.0, fall: 88.0, bands: &[(3000.0, 0.8, 1.0), (1700.0, 0.8, 0.6)],
                bend: &[(0.0, -7.0), (0.45, 4.0), (1.0, -8.0)], db: -7.0, again: Again(3, 145.0, 40.0, -1.0, -2.0), ..PLAIN }),
        // The chain is pulled, "tk", and lets go, "tock".
        Switch => of!(-35.0, 0.6,
            Layer { len: 9.0, rise: 0.7, fall: 4.0, fade: 2.5, bands: &[(2300.0, 4.0, 1.0), (950.0, 3.0, 0.7)], ..PLAIN },
            Layer { len: 40.0, rise: 0.8, fall: 15.0, fade: 9.0, hz: 620.0, db: -6.0, ..TONE },
            Layer { at: 85.0, len: 12.0, rise: 0.7, fall: 5.0, fade: 3.0, bands: &[(1600.0, 4.0, 1.0), (640.0, 3.0, 0.8)], db: -2.0, ..PLAIN },
            Layer { at: 85.0, len: 45.0, rise: 0.8, fall: 15.0, fade: 11.0, hz: 440.0, db: -8.0, ..TONE }),
        Crack => of!(-32.0, 3.0,
            Layer {
                len: 9.0, rise: 0.6, fall: 4.0, fade: 2.0, bands: &[(2600.0, 3.0, 1.0), (1500.0, 3.0, 0.7), (4200.0, 4.0, 0.15)],
                again: Again(4, 17.0, 9.0, 0.0, -0.8), ..PLAIN },
            Layer {
                at: 95.0, len: 9.0, rise: 0.6, fall: 4.0, fade: 2.0, bands: &[(2200.0, 3.0, 1.0), (1300.0, 3.0, 0.7)], db: -5.0,
                again: Again(3, 26.0, 14.0, 1.0, -2.0), ..PLAIN },
            Layer { len: 40.0, rise: 0.7, fall: 15.0, fade: 8.0, hz: 1050.0, db: -8.0, ..TONE }),
        // "Kra-k-k ... plop, tk-tk": cracks run round the shell, the halves come apart with the sound of a jar being opened, and
        // rock to rest.
        Hatch => of!(-33.0, 1.5,
            Layer { from: Grain(1500.0), len: 26.0, rise: 0.7, fall: 14.0, bands: SHELL, ..PLAIN },
            Layer { from: Grain(170.0), at: 20.0, len: 225.0, rise: 150.0, fall: 40.0, bands: SHELL, bend: &[(0.0, -3.0), (1.0, 3.0)], db: 2.0, ..PLAIN },
            Layer { at: 240.0, len: 62.0, rise: 2.0, fall: 24.0, fade: 20.0, hz: 440.0, bend: &[(0.0, 0.0), (1.0, 9.0)], db: -3.0, ..TONE },
            Layer { at: 238.0, len: 60.0, rise: 1.5, fall: 34.0, fade: 16.0, bands: &[(800.0, 2.5, 1.0), (1900.0, 2.0, 0.5)], db: -5.0, ..PLAIN },
            Layer { at: 345.0, len: 26.0, rise: 0.8, fall: 12.0, fade: 6.0, hz: 1650.0, db: -9.0, again: Again(3, 66.0, 8.0, 1.0, -3.0), ..TONE },
            Layer { at: 345.0, len: 10.0, rise: 0.6, fall: 5.0, fade: 2.0, bands: SHELL, db: -8.0, again: Again(3, 66.0, 8.0, 1.0, -3.0), ..PLAIN }),
        // "Tik, tik, tik-tik-trrrr-r-r r": it drops and bounces, each time half as high, so sooner and softer; then it rolls,
        // and as it is not round, one hears every turn of it, slower and slower.
        Kernel => of!(-35.0, 1.5,
            Layer { len: 30.0, rise: 0.7, fall: 14.0, fade: 6.0, hz: 1450.0, ..TONE },
            Layer { len: 9.0, rise: 0.6, fall: 5.0, fade: 2.0, bands: GRIT, db: 1.0, ..PLAIN },
            Layer { at: 128.0, len: 30.0, rise: 0.7, fall: 14.0, fade: 5.0, hz: 1560.0, db: -3.0, ..TONE },
            Layer { at: 128.0, len: 9.0, rise: 0.6, fall: 5.0, fade: 2.0, bands: GRIT, db: -2.0, ..PLAIN },
            Layer { at: 216.0, len: 28.0, rise: 0.7, fall: 14.0, fade: 5.0, hz: 1500.0, db: -6.0, again: Again(2, 58.0, 4.0, 1.5, -2.0), ..TONE },
            Layer { at: 216.0, len: 9.0, rise: 0.6, fall: 5.0, fade: 2.0, bands: GRIT, db: -5.0, again: Again(2, 58.0, 4.0, 1.5, -2.0), ..PLAIN },
            Layer {
                from: Grain(2500.0), at: 305.0, len: 560.0, rise: 14.0, fall: 330.0, bands: GRIT, bend: &[(0.0, 0.0), (1.0, -9.0)], flutter: [21.0, 0.95],
                db: -5.0, ..PLAIN }),
        // "Krrrrip - fft": the holes along the top give way one after the other, and big threads of paper between them (many
        // fine ones would be a scrape); then the page swings free.
        Tear => of!(-34.0, 1.0,
            Layer {
                from: Grain(600.0), len: 420.0, rise: 12.0, fall: 50.0, bands: PAPER, bend: &[(0.0, 0.0), (0.5, -1.0), (1.0, 3.0)],
                flutter: [80.0, 0.65], ..PLAIN },
            Layer {
                len: 420.0, rise: 12.0, fall: 50.0, bands: PAPER, bend: &[(0.0, 0.0), (0.5, -1.0), (1.0, 3.0)], flutter: [80.0, 0.65], db: -3.0, ..PLAIN },
            Layer {
                at: 390.0, len: 150.0, rise: 24.0, fall: 100.0, bands: &[(700.0, 0.9, 1.0), (1700.0, 1.0, 0.6)], bend: &[(0.0, 4.0), (1.0, -6.0)],
                flutter: [26.0, 0.7], db: -9.0, ..PLAIN }),
        // "Pa!": a thin board held up with a jerk. It is flat, so it claps, on one edge and then on the other; it is wood, so it
        // knocks; and it shakes on its stick.
        Board => of!(-33.0, 1.0,
            Layer { len: 40.0, rise: 1.2, fall: 20.0, fade: 9.0, bands: FLAT, ..PLAIN },
            Layer { at: 14.0, len: 60.0, rise: 1.2, fall: 34.0, fade: 9.0, bands: FLAT, db: -3.0, ..PLAIN },
            Layer { from: Tone(2.76, 0.3, 12.0), at: 14.0, len: 70.0, rise: 1.2, fall: 34.0, fade: 15.0, hz: 520.0, db: -6.0, ..TONE },
            Layer {
                at: 62.0, len: 30.0, rise: 1.5, fall: 16.0, fade: 7.0, bands: &[(1100.0, 1.5, 1.0), (2300.0, 1.6, 0.4)], db: -14.0,
                again: Again(3, 38.0, 4.0, 0.0, -4.0), ..PLAIN }),
        // "Pfumm ... pf-pf": as `Thud` it begins slowly, or it would be a shot. Air out of the mattress, its weight, the quilt that
        // flutters down after it; and two small hops.
        Bed => of!(-31.0, 0.8,
            Layer { len: 210.0, rise: 26.0, fall: 150.0, fade: 55.0, bands: MATTRESS, bend: &[(0.0, 5.0), (1.0, -9.0)], ..PLAIN },
            Layer {
                from: Tone(1.0, 1.2, 50.0), len: 130.0, rise: 15.0, fall: 80.0, fade: 36.0, hz: 150.0, bend: &[(0.0, -6.0), (0.25, 6.0), (1.0, -3.0)],
                db: -10.0, ..TONE },
            Layer {
                at: 25.0, len: 260.0, rise: 90.0, fall: 150.0, bands: &[(1100.0, 0.6, 1.0), (2600.0, 0.7, 0.6), (450.0, 0.8, 0.5)],
                bend: &[(0.0, -5.0), (0.4, 3.0), (1.0, -8.0)], db: -12.0, ..PLAIN },
            Layer {
                at: 300.0, len: 140.0, rise: 14.0, fall: 95.0, fade: 40.0, bands: MATTRESS, bend: &[(0.0, 3.0), (1.0, -9.0)], db: -11.0,
                again: Again(2, 150.0, 6.0, -1.0, -6.0), ..PLAIN },
            Layer {
                from: Tone(1.0, 1.0, 40.0), at: 300.0, len: 95.0, rise: 9.0, fall: 60.0, fade: 28.0, hz: 165.0, bend: &[(0.0, -5.0), (0.25, 5.0), (1.0, -3.0)],
                db: -20.0, again: Again(2, 150.0, 6.0, 0.5, -6.0), ..TONE }),
        // "Bo": as `Pop`, but small and wet, and a drop of it falls.
        Plop => of!(-34.0, 1.2,
            Layer { len: 48.0, rise: 1.5, fall: 14.0, fade: 18.0, hz: 620.0, bend: &[(0.0, 0.0), (1.0, 12.0)], ..TONE },
            Layer { len: 5.0, rise: 0.5, fall: 2.0, fade: 1.2, bands: &[(2400.0, 1.5, 1.0)], db: -12.0, ..PLAIN },
            Layer { at: 72.0, len: 22.0, rise: 1.2, fall: 10.0, fade: 8.0, hz: 1300.0, bend: &[(0.0, 0.0), (1.0, 8.0)], db: -12.0, ..TONE }),
        // "Tshaaa - sh-sh-sh": steel bites into snow all at once, bright, and gets duller as it slows down; under that the weight that
        // leans on it; in it the grains, big ones, or it would be a tap left running. Then what flew up patters down.
        Brake => of!(-28.0, 0.8,
            Layer {
                len: 430.0, rise: 7.0, fall: 330.0, fade: 210.0, bands: &[(3100.0, 0.8, 1.0), (5200.0, 1.0, 0.5), (1500.0, 0.9, 0.7)],
                bend: &[(0.0, 2.0), (0.15, 4.0), (1.0, -10.0)], ..PLAIN },
            Layer {
                from: Grain(1300.0), len: 420.0, rise: 5.0, fall: 300.0, bands: &[(2600.0, 1.4, 1.0), (4300.0, 1.6, 0.6)],
                bend: &[(0.0, 3.0), (1.0, -7.0)], db: -2.0, ..PLAIN },
            Layer { len: 260.0, rise: 16.0, fall: 200.0, fade: 90.0, bands: PILLOW, bend: &[(0.0, 4.0), (1.0, -9.0)], db: -6.0, ..PLAIN },
            Layer {
                from: Grain(190.0), at: 350.0, len: 620.0, rise: 120.0, fall: 420.0, bands: &[(1900.0, 1.6, 1.0), (900.0, 1.2, 0.7)],
                bend: &[(0.0, 2.0), (1.0, -5.0)], db: -13.0, ..PLAIN }),
        Ding | Fanfare | Lullaby | Morning | Farewell | Return | Midnight => (0.0, 0.0, Vec::new()),
    }
}

/// Every part of its body has its note, one of C D E G A, so that pinched all over it stays in tune. Pinched again and
/// again (`up` times before), a part climbs to the next of them, five at most and never above A5, which would be a squeal.
/// From then on it rocks to and fro up there.
pub fn note(r: Region, up: u32) -> f32 {
    let base = match Sound::duang(r) {
        DuangBelly => -1, // A3
        DuangHead => 0,   // C4
        DuangWing => 3,   // G4
        DuangTail => 4,   // A4
        DuangFoot => 5,   // C5
        _ => 2,           // E4
    };
    let most = (9 - base).min(5) as u32;
    let i = base + if up <= most { up } else { most - (up - most) % 2 } as i32;
    let semis = 12 * i.div_euclid(5) + [0, 2, 4, 7, 9][i.rem_euclid(5) as usize];
    261.63 * (semis as f32 / 12.0).exp2()
}

/// Let go, flesh swings back past its place and rings out. Its pitch does the same: the sound follows the spring
/// that moves the picture, so that eye and ear count the same wobbles; how high it is played changes nothing in that.
/// A snap down from where `stretch` had got to ("d"), a tone for the rubber, a throat for the "uang". Pulled further it
/// is longer, brighter, swings wider and wobbles more often. `throat`: how loud, dB; low down it must not take over, or
/// it is rude.
fn duang(c: &Cue, r: Region, throat: f32) -> Vec<Layer> {
    let own = flesh(r).tone;
    // (Drawn flesh does not start from rest when it is let go, see soft.rs.)
    let ring = c.ring.unwrap_or(Ring { hz: own.hz, damp: own.damp, snap: 0.75 });
    let (hz, pull) = (note(r, 0) * c.pitch, c.pull);
    // In ms: one swing, and the time after which a third of it is left. However limp the flesh is, one whole swing is heard;
    // but its curl nods for ever, and nobody wants to hear all of that.
    let (once, die) = (1000.0 / ring.hz, (1000.0 / (TAU * ring.hz * ring.damp)).min(600.0));
    let len = (die * lerp(2.1, 3.7, pull)).max(once * 1.15);
    let fade = (die * lerp(0.9, 1.9, pull)).max(once * 0.5);
    let deep = lerp(3.5, 10.0, pull);
    // The higher, the purer, as with all small things: or the top of the scale would be shrill.
    let rough = lerp(1.6, 3.6, pull) * (330.0 / hz).sqrt().min(1.0);
    let body = Layer {
        from: Tone(2.0, rough, 300.0), len, rise: 3.0, fall: len * 0.4, fade, hz, wobble: (ring, deep, 0.3),
        open: const { &[(0.0, 0.6), (1.0, 0.35)] }, ..TONE };
    vec![
        body,
        Layer { from: Reed(0.8), rise: 6.0, wobble: (ring, deep, 0.38), bands: UA, open: const { &[(0.0, 0.55), (1.0, 0.25)] }, db: throat, ..body },
        Layer {
            from: Tone(2.0, 0.6, 0.0), len: 24.0, rise: 1.0, fall: 14.0, hz: hz * lerp(1.0, 2.0, pull), bend: const { &[(0.0, 0.0), (1.0, -14.0)] },
            db: lerp(-16.0, -8.0, pull), ..TONE },
        Layer { len: 9.0, rise: 0.7, fall: 6.0, fade: 3.0, bands: const { &[(1700.0, 1.5, 1.0)] }, db: lerp(-20.0, -13.0, pull), ..PLAIN },
    ]
}

/// One notch of a rubber band under the fingers: it slips, creaking, and rings the higher the tighter it is. It begins
/// where `SquishIn` ends, and pulled all the way it is where the duang snaps back from.
fn stretch(c: &Cue) -> Vec<Layer> {
    let ring = Layer {
        from: Tone(2.0, 0.4, 0.0), len: 110.0, rise: 25.0, fall: 50.0, hz: 330.0 * c.pitch * c.pull.exp2(), bend: const { &[(0.0, -2.0), (1.0, 1.0)] },
        db: -4.0, ..TONE };
    let slip = Layer {
        from: Grain(180.0), hz: 440.0 * c.pitch, bands: const { &[(900.0, 9.0, 1.0), (1800.0, 9.0, 0.6)] },
        bend: const { &[(0.0, -3.0), (1.0, 4.0)] }, db: 0.0, ..ring };
    vec![ring, slip]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_voice_says_everything_in_its_own_way() {
        for to in &VOICES[1..] {
            for s in Sound::all() {
                for (was, mut l) in written(&Cue::new(s, 1.0, 1.0)).2.into_iter().map(|l| (l, l)) {
                    recast(&mut l, to);
                    // Yawns, snores and the lullaby have a throat of their own.
                    assert_eq!(l.bands == to.bands, was.bands == WILD.bands, "{s:?}");
                    // The time it takes to say something may count for pictures; crumbs and flesh are the same for all.
                    assert!(l.at == was.at && l.hz == was.hz && (was.breath > 0.0 || l.len == was.len), "{s:?}");
                }
            }
            let mut quack = written(&Cue::new(Quack, 1.0, 1.0)).2[0];
            recast(&mut quack, to);
            assert!(quack.len == to.len && quack.bend == to.bend && quack.rasp == to.rasp && quack.breath == to.breath);
        }
    }
}
