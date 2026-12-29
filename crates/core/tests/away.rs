//! Its empty nest on the desktop. Everything people do about it is answered, everything can be touched, nothing is cut
//! off at the edge of the picture; and as long as nobody does anything, it is quiet.
mod common;
use common::{at, clock, there, Life, DESK};
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pet, Pointer, UNITS};
use gaga_core::pond::{Trip, AUNT, BITTEN, CARD, REPLY};
use gaga_core::synth::{Cue, Sound};
use gaga_core::util::Now;
use std::collections::HashSet;

const DT: f64 = 1.0 / 30.0;
// Where things are, from its spot (duck units, y up).
const NEST: Vec2 = Vec2::new(0.04, 0.15);
const LETTER: Vec2 = Vec2::new(-0.42, -0.20);
const PLATE: Vec2 = Vec2::new(0.50, -0.16);
const SIGN: Vec2 = Vec2::new(-1.00, 0.75);
/// Whatever is held up to be read covers this spot; so does nothing else.
const SHEET: Vec2 = Vec2::new(0.60, 1.05);

struct Camp {
    p: Pet,
    now: Now,
    cues: Vec<Cue>,
}

impl Camp {
    /// It left `gone` seconds ago, for `total` seconds; three in the afternoon.
    fn new(gone: f64, total: f64) -> Self {
        let now = at(0, 15, 0);
        let mut p = Pet::new(7, now);
        (p.areas, p.spot, p.world) = (vec![DESK], Vec2::new(960.0, 700.0), there(1.0));
        p.home = p.spot;
        p.memory.born = now.unix - 1e6;
        p.memory.trips = 2;
        p.memory.trip = Some(Trip { from: now.unix - gone, until: now.unix - gone + total, total, ..Trip::default() });
        p.begin();
        let mut c = Camp { p, now, cues: vec![] };
        c.go(1.5);
        assert_eq!(c.p.doing(), "away");
        c
    }
    fn step(&mut self, dt: f64) {
        self.now = clock(self.now.unix + dt);
        self.p.tick(dt.min(DT) as f32, self.now);
        self.cues.extend(self.p.cues());
    }
    fn go(&mut self, secs: f64) {
        for _ in 0..(secs / DT).round() as usize {
            self.step(DT);
        }
    }
    /// So many seconds on the wall; its body lives a thirtieth of that.
    fn quick(&mut self, secs: f64) {
        for _ in 0..secs as usize {
            self.step(1.0);
        }
    }
    fn trip(&self) -> &Trip {
        self.p.memory.trip.as_ref().expect("it is still out")
    }
    fn marks(&self) -> u8 {
        self.trip().marks
    }
    fn desk(&self, at: Vec2) -> Vec2 {
        self.p.spot + Vec2::new(at.x, -at.y) * self.p.unit()
    }
    /// One line of the menu: the brain hears of it, then the act.
    fn choose(&mut self, id: u32) {
        self.p.command(id);
        self.step(DT);
        self.step(DT);
    }
    fn click(&mut self, at: Vec2, what: &str) {
        self.p.frame();
        let at = self.desk(at);
        assert!(self.p.pointer(Pointer::Down(at)), "{what} cannot be touched");
        self.step(DT);
        self.p.pointer(Pointer::Up(at));
        self.go(0.8);
    }
    /// How much there is to be seen (0 to 255) at these spots: the most of it, in the body or in the air.
    fn seen(&mut self, air: bool, spots: impl Iterator<Item = Vec2>) -> u8 {
        let at: Vec<Vec2> = spots.map(|q| self.desk(q)).collect();
        let f = self.p.frame();
        let c = if air { f.air } else { f.body };
        let px = |q: &Vec2| {
            let (x, y) = (q.x as i32 - f.x, q.y as i32 - f.y);
            if x < 0 || y < 0 || x as usize >= c.w || y as usize >= c.h { 0 } else { c.px[y as usize * c.w + x as usize][3] }
        };
        at.iter().map(px).max().unwrap_or(0)
    }
    /// What is painted now, at any place on the desktop: the body, or what is in the air.
    fn picture(&mut self) -> impl Fn(Vec2) -> [u8; 4] {
        self.layer(false)
    }
    fn layer(&mut self, air: bool) -> impl Fn(Vec2) -> [u8; 4] {
        let f = self.p.frame();
        let c = if air { f.air } else { f.body };
        let (at, wide, high, px) = (Vec2::new(f.x as f32, f.y as f32), c.w, c.h, c.px.clone());
        move |q| {
            let q = (q - at).floor();
            if q.min_element() < 0.0 || q.x as usize >= wide || q.y as usize >= high { [0; 4] } else { px[q.y as usize * wide + q.x as usize] }
        }
    }
    /// A sheet is held up.
    fn reads(&mut self) -> bool {
        self.seen(false, [SHEET].into_iter()) == 255
    }
    /// Words hang in the air above the nest.
    fn told(&mut self) -> bool {
        self.seen(true, (0..60).map(|i| Vec2::new(0.15 + (i as f32 - 30.0) * 0.02, 1.38))) > 128
    }
}

#[test]
fn every_call_is_answered_and_five_in_a_row_are_different() {
    let mut c = Camp::new(60.0, 3600.0);
    for round in 0..3 {
        let mut all = HashSet::new();
        for k in 0..5 {
            c.cues.clear();
            c.choose(id::CALL);
            let mut words = false;
            for _ in 0..30 {
                c.go(0.2);
                words |= c.told();
            }
            assert!(words, "call {k} of round {round}: nobody says anything");
            // Every one of them has its own sounds, the rings on the water have none.
            all.insert(c.cues.iter().map(|q| (q.sound as u8, (q.pitch * 100.0) as i32)).collect::<Vec<_>>());
        }
        assert_eq!(all.len(), 5, "round {round}: {all:?}");
    }
}

/// The sign keeps its size when the duck is a small one, for its words have to be read: what the storyteller says hangs above it.
#[test]
fn the_storyteller_does_not_write_on_the_sign() {
    for size in 0..3 {
        let mut c = Camp::new(60.0, 3600.0);
        c.p.settings.size = size;
        c.go(2.0);
        let mut told = 0;
        for _ in 0..5 {
            c.choose(id::CALL);
            for _ in 0..30 {
                c.go(0.2);
                let (spot, u) = (c.p.spot, c.p.unit());
                let f = c.p.frame();
                let (left, right) = ((spot.x - 1.5 * u) as i32 - f.x, (spot.x - 0.15 * u) as i32 - f.x);
                let low = ((spot.y - 0.35 * u) as i32 - f.y) as usize;
                let on = |c: &gaga_core::canvas::Canvas, x: usize, y: usize| x < c.w && c.px[y * c.w + x][3] > 128;
                let both = (0..low).map(|y| (left.max(0)..right).filter(|x| on(f.body, *x as usize, y) && on(f.air, *x as usize, y)).count()).sum::<usize>();
                assert!(both == 0, "size {size}: {both} pixels of the sign are written over");
                told += (0..low).any(|y| (left.max(0) as usize..f.air.w).any(|x| on(f.air, x, y))) as usize;
            }
        }
        assert!(told > 20, "size {size}: only {told} pictures with words");
    }
}

/// What the storyteller says has no bubble. It hangs over whatever is open there, a white page full of black letters above all: around
/// every letter there is enough cream, and nothing of the page comes through that.
#[test]
fn what_the_storyteller_says_can_be_read_over_a_page() {
    for size in 0..3 {
        let mut c = Camp::new(60.0, 3600.0);
        c.p.settings.size = size;
        c.go(2.0);
        c.choose(id::CALL);
        c.go(2.6);
        let low = c.desk(Vec2::Y * 1.15).y as i32;
        let f = c.p.frame();
        let at = |x: i32, y: i32| if x.min(y) < 0 || x >= f.air.w as i32 { [0; 4] } else { f.air.px[y as usize * f.air.w + x as usize] };
        let light = |p: [u8; 4]| p[..3].iter().map(|c| *c as i32).sum::<i32>() / 3;
        let (mut ink, mut bare) = (0, 0);
        for y in 0..low - f.y {
            for x in 0..f.air.w as i32 {
                // A letter is dark. Three pixels away there may be more of it, or cream; but not the desktop.
                if at(x, y)[3] > 200 && light(at(x, y)) < 110 {
                    ink += 1;
                    bare += [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().filter(|q| at(x + q.0, y + q.1)[3] < 215).count();
                }
            }
        }
        assert!(ink > 150, "size {size}: {ink} dark pixels are no letters");
        assert!(bare == 0, "size {size}: {bare} places right beside a letter let the page through");
    }
}

/// On a telephone all of it becomes so small that it fits onto the page (`fit` in crates/web), however large people like their duck.
/// A large one is no larger there than one of middle size: so all that can be read is as large, too, and stands where it did.
#[test]
fn on_a_telephone_a_large_one_has_no_smaller_letters() {
    for wide in [320.0, 360.0, 390.0, 430.0] {
        let [middle, large] = [1, 2].map(|size: u8| {
            let mut c = Camp::new(600.0, 3600.0);
            c.p.settings.size = size;
            c.p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 700.0, scale: wide / (4.27 * UNITS[size as usize]) }];
            (c.p.spot, c.p.home) = (Vec2::new(0.6 * wide, 600.0), Vec2::new(0.6 * wide, 600.0));
            c.go(2.0);
            // The sign alone; the storyteller; a letter.
            let mut seen = vec![];
            for id in [None, Some(id::LAMP), Some(id::CALL)] {
                if let Some(id) = id {
                    c.choose(id);
                }
                c.go(1.2);
                let f = c.p.frame();
                seen.push((f.x, f.y, f.body.w, f.body.px.clone(), f.air.px.clone()));
            }
            c.click(LETTER, "the letter");
            let f = c.p.frame();
            seen.push((f.x, f.y, f.body.w, f.body.px.clone(), f.air.px.clone()));
            seen
        });
        for (k, (m, l)) in middle.iter().zip(&large).enumerate() {
            assert_eq!((m.0, m.1, m.2), (l.0, l.1, l.2), "{wide} wide, picture {k}: it is not where the other is");
            let other = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| (0..4).any(|i| a[i].abs_diff(b[i]) > 8)).count();
            let off = other(&m.3, &l.3) + other(&m.4, &l.4);
            // (Its size is not the same down to the last bit: here and there a pixel at a rim is another one.)
            assert!(off < 30, "{wide} wide, picture {k}: {off} pixels are not as they are with one of middle size");
        }
    }
}

#[test]
fn called_when_it_is_near_it_comes() {
    let mut c = Camp::new(3000.0, 3600.0);
    for _ in 0..30 {
        c.choose(id::CALL);
        if c.trip().until <= c.now.unix + 45.0 {
            break;
        }
        // It did not follow. Once more, from the beginning.
        c.go(5.0);
        let now = c.now.unix;
        c.p.memory.trip = Some(Trip { from: now - 3000.0, until: now + 600.0, total: 3600.0, ..Trip::default() });
    }
    assert!(c.cues.iter().all(|q| q.sound != Sound::Quack));
    c.go(6.0);
    assert!(c.cues.iter().any(|q| q.sound == Sound::Quack), "it says nothing on its way");
    c.quick(45.0);
    c.go(3.0);
    assert_ne!(c.p.doing(), "away");
}

#[test]
fn mail_is_opened_and_put_away_with_a_click() {
    let mut c = Camp::new(600.0, 3600.0);
    assert!(!c.reads());
    c.click(LETTER, "the letter");
    assert!(c.reads(), "it does not open");
    c.click(SHEET, "the open letter");
    assert!(!c.reads(), "it does not close");
    c.click(LETTER, "the letter");
    c.click(LETTER, "the letter under the open one");
    assert!(!c.reads(), "it does not close with a click on what lies there");
    // No mail yet: the sign only trembles.
    c.click(SIGN, "the sign");
    assert!(!c.reads());

    // The seal on the sign leads to what nobody has read.
    let mut c = Camp::new(1900.0, 3600.0);
    c.choose(id::WRITE + 2);
    c.quick(700.0);
    c.p.asks();
    for (mark, what) in [(REPLY, "answer"), (CARD, "postcard"), (AUNT, "aunt's note")] {
        assert_eq!(c.marks() & mark, 0, "the {what} was read by nobody");
        c.click(SIGN, "the sign");
        assert!(c.reads(), "the {what} does not open");
        assert_eq!(c.marks() & mark, mark, "the {what} is new for ever");
        assert!(c.p.asks().contains(&Ask::Save));
    }
    c.click(SHEET, "the open note");
    c.click(SIGN, "the sign");
    assert!(!c.reads(), "there is no more mail");
    // One more letter, one more answer.
    c.choose(id::WRITE);
    assert_eq!(c.marks() & REPLY, 0);
}

/// The button behind which fingers find the menu floats beside the nest while it is away (`beside` in site/page.js). Whatever
/// is held up to be read, and wherever they have carried the nest: no sheet lies over it. They can answer at once what they
/// have just read, and a tap anywhere on a sheet puts that away.
#[test]
fn no_sheet_lies_over_the_button() {
    let mut c = Camp::new(1900.0, 3600.0);
    // (Nobody has been there for so long that no leaf comes flying either.)
    (c.p.means, c.p.world) = (Means::Touch, there(2000.0));
    // So wide, down to the ground, and drawn so large, unless less of it fits onto the screen.
    let screens = [(320.0, 506.0, 0.8), (360.0, 578.0, 0.8), (390.0, 782.0, 1.3), (430.0, 870.0, 1.4), (844.0, 328.0, 0.7), (768.0, 962.0, 1.4)];
    let (mut bad, mut all) = (vec![], 0);
    for ((wide, ground, zoom), size) in screens.into_iter().flat_map(|s| (0..3).map(move |size| (s, size))) {
        let zoom = f32::min(zoom, wide / (4.27 * UNITS[size as usize]));
        let u = zoom * UNITS[size as usize];
        c.p.settings.size = size;
        c.p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: ground, scale: zoom }];
        // Where it stands at first; in both corners; in the air, and close under the upper edge.
        for (x, y) in [(0.66, 1.0), (0.02, 1.0), (0.98, 1.0), (0.35, 0.7), (0.70, 0.4), (0.05, 0.4)] {
            let spot = Vec2::new(x * wide, (y * ground).min(ground - 0.44 * u).max(1.6 * u));
            (c.p.spot, c.p.home) = (spot, spot);
            let now = c.now.unix;
            c.p.memory.trip = Some(Trip { from: now - 1900.0, until: now + 1700.0, total: 3600.0, snack: true, lamp: true, answer: now - 1.0, ..Trip::default() });
            c.go(1.5);
            // (Not further than its cheek is wide.)
            let spot = c.p.spot;
            let aside = ((1.52 * u - spot.x).max(0.0) + (wide - 1.42 * u - spot.x).min(0.0)).clamp(-1.2 * u, 1.2 * u);
            let button = Vec2::new((spot.x + aside + 1.1 * u - 22.0).clamp(8.0, wide - 52.0), (spot.y - 0.72 * u - 48.0).max(8.0)) + 22.0;
            for (what, at) in [("letter", LETTER), ("answer", SIGN), ("postcard", SIGN), ("aunt's note", SIGN)] {
                // (The sign keeps its size when the duck is a small one: its left end stays where it is.)
                let board = (120.0 / UNITS[size as usize]).clamp(1.0, 1.6);
                let at = if at == SIGN { Vec2::new(-1.44 + 0.40 * board, 0.66 * board) } else { at };
                let (at, before) = (c.desk(at) + Vec2::X * aside, c.picture());
                let tap = |c: &mut Camp, at: Vec2| {
                    c.p.frame();
                    c.p.pointer(Pointer::Down(at));
                    c.step(DT);
                    c.p.pointer(Pointer::Up(at));
                    c.p.pointer(Pointer::Lost);
                    c.go(0.8);
                };
                tap(&mut c, at);
                let now = c.picture();
                let over = (0..44 * 44).map(|i| Vec2::new((i % 44) as f32, (i / 44) as f32) - 21.5).filter(|q| q.length() < 22.0 && now(button + q)[3] > 60).count();
                // What is new is the sheet.
                let new: Vec<Vec2> = (0..(wide * ground) as usize).map(|i| Vec2::new((i % wide as usize) as f32, (i / wide as usize) as f32)).filter(|q| {
                    let (a, b) = (before(*q), now(*q));
                    b[3] == 255 && a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 40)
                }).collect();
                let what = format!("{wide} by {ground}, size {size}, nest at {:.0}, {:.0}: the {what}", spot.x, spot.y);
                assert!(new.len() as f32 > 0.5 * 220.0 * 112.0 * zoom * zoom, "{what} does not open");
                tap(&mut c, new.iter().sum::<Vec2>() / new.len() as f32);
                let now = c.picture();
                let still = new.iter().filter(|q| before(**q).iter().zip(now(**q)).any(|(a, b)| a.abs_diff(b) > 40)).count();
                assert!(still * 20 < new.len(), "{what} is not put away");
                all += 1;
                if over > 0 {
                    bad.push(format!("{what} lies over {over} pixels of the button"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {all}: {bad:#?}", bad.len());
}

/// Nor do the words that come from far away, which hang over the sign on a strip of cream. They go to the left of it where they are long,
/// and hang neither over the sign nor beyond the edge of the screen there.
#[test]
fn no_words_from_afar_lie_over_the_button() {
    let mut c = Camp::new(1900.0, 3600.0);
    (c.p.means, c.p.world) = (Means::Touch, there(2000.0));
    let screens = [(320.0, 506.0, 0.8), (360.0, 578.0, 0.8), (390.0, 782.0, 1.3), (430.0, 870.0, 1.4), (844.0, 328.0, 0.7), (768.0, 962.0, 1.4)];
    let (mut bad, mut all) = (vec![], 0);
    for ((wide, ground, zoom), size) in screens.into_iter().flat_map(|s| (0..3).map(move |size| (s, size))) {
        let zoom = f32::min(zoom, wide / (4.27 * UNITS[size as usize]));
        let u = zoom * UNITS[size as usize];
        c.p.settings.size = size;
        c.p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: ground, scale: zoom }];
        for (x, y) in [(0.66, 1.0), (0.02, 1.0), (0.98, 1.0), (0.35, 0.7), (0.70, 0.4), (0.05, 0.4)] {
            let spot = Vec2::new(x * wide, (y * ground).min(ground - 0.44 * u).max(1.6 * u));
            (c.p.spot, c.p.home) = (spot, spot);
            let now = c.now.unix;
            c.p.memory.trip = Some(Trip { from: now - 1900.0, until: now + 1700.0, total: 3600.0, ..Trip::default() });
            c.go(1.5);
            let spot = c.p.spot;
            let aside = ((1.52 * u - spot.x).max(0.0) + (wide - 1.42 * u - spot.x).min(0.0)).clamp(-1.2 * u, 1.2 * u);
            let button = Vec2::new((spot.x + aside + 1.1 * u - 22.0).clamp(8.0, wide - 52.0), (spot.y - 0.72 * u - 48.0).max(8.0)) + 22.0;
            // (Each time it says something else.)
            for trips in 2..5 {
                (c.p.memory.trips, c.p.memory.trip.as_mut().unwrap().lamp) = (trips, false);
                c.choose(id::LAMP);
                c.go(1.2);
                let now = c.layer(true);
                let over = (0..44 * 44).map(|i| Vec2::new((i % 44) as f32, (i / 44) as f32) - 21.5).filter(|q| q.length() < 22.0 && now(button + q)[3] > 60).count();
                // The strip itself, on the screen and beyond its edges.
                let strip: Vec<(i32, i32)> = (-60..ground as i32).flat_map(|y| (-60..wide as i32 + 60).map(move |x| (x, y))).filter(|&(x, y)| now(Vec2::new(x as f32, y as f32))[3] > 200).collect();
                let (from, to) = (strip.iter().map(|p| p.0).min().unwrap_or(0), strip.iter().map(|p| p.0).max().unwrap_or(0));
                all += 1;
                if over > 0 || to - from < 60 || from < 0 || to >= wide as i32 {
                    bad.push(format!("{wide} by {ground}, size {size}, nest at {:.0}, {:.0}: the words, from {from} to {to}, lie over {over} pixels of the button", spot.x, spot.y));
                }
                c.go(8.0);
            }
        }
    }
    assert!(bad.is_empty(), "{} of {all}: {bad:#?}", bad.len());
}

#[test]
fn a_finger_carries_it_away() {
    let mut c = Camp::new(600.0, 3600.0);
    let spot = c.p.spot;
    c.p.frame();
    let from = c.desk(NEST);
    assert!(c.p.pointer(Pointer::Down(from)));
    for i in 1..=10 {
        c.p.pointer(Pointer::Move(from + Vec2::new(-20.0, -10.0) * i as f32));
        c.step(DT);
    }
    c.p.pointer(Pointer::Up(from + Vec2::new(-200.0, -100.0)));
    c.go(0.5);
    let way = c.p.spot - spot;
    assert!(way.distance(Vec2::new(-200.0, -100.0)) < 2.0, "it went {way}");
    assert_eq!(c.p.home, c.p.spot, "and it will not come home there");
    assert!(!c.reads());
}

#[test]
fn nobody_sees_who_eats_from_the_plate() {
    let mut c = Camp::new(60.0, 3600.0);
    c.choose(id::SNACK);
    c.go(1.0);
    // Somebody waits beside it.
    let near = c.desk(PLATE + Vec2::new(0.3, 0.6));
    c.p.pointer(Pointer::Move(near));
    c.quick(600.0);
    assert_eq!(c.marks() & BITTEN, 0, "it was seen");
    c.p.pointer(Pointer::Move(Vec2::new(5.0, 5.0)));
    c.go(1.0);
    assert_eq!(c.marks() & BITTEN, BITTEN);
    assert!(!c.told());
    let plate = c.desk(PLATE);
    c.p.pointer(Pointer::Move(plate));
    c.go(1.0);
    assert!(c.told(), "nobody tells what has happened");
}

#[test]
fn what_has_happened_is_still_there_after_a_new_start() {
    let mut c = Camp::new(1900.0, 3600.0);
    c.choose(id::SNACK);
    c.choose(id::LAMP);
    c.quick(200.0);
    c.click(SIGN, "the sign");
    let kept = c.p.save();
    let mut p = Pet::new(8, c.now);
    p.areas = vec![DESK];
    p.load(&kept);
    p.begin();
    assert_eq!(p.memory.trip, c.p.memory.trip);
    assert_eq!((c.marks(), p.doing()), (BITTEN | CARD, "away"));
}

#[test]
fn it_comes_home_in_time_whatever_goes_on() {
    for (what, most) in [("nothing", 1.5), ("letter", 2.0), ("call", 8.0), ("lamp", 8.0)] {
        let mut c = Camp::new(3595.0, 3600.0);
        c.go(1.5);
        match what {
            "letter" => c.click(LETTER, "the letter"),
            "call" => c.choose(id::CALL),
            "lamp" => c.choose(id::LAMP),
            _ => {}
        }
        c.go(3.5);
        let mut late = 0.0;
        while c.p.doing() == "away" && late < 60.0 {
            c.go(0.1);
            late += 0.1;
        }
        assert!(late < most, "{what}: {late} seconds late");
    }
}

/// It leaves, is away, and comes home. From the moment it goes into the reeds until it sits in its nest again, that is
/// never missing, not in a single picture: one act hands it on to the next.
#[test]
fn its_nest_waits_for_it() {
    for spot in [Vec2::new(960.0, 700.0), Vec2::new(1880.0, 1030.0)] {
        let mut c = Camp::new(60.0, 3600.0);
        (c.p.memory.trip, c.p.spot, c.p.home) = (None, spot, spot);
        c.p.mood.set(0.0);
        c.p.play(acts::by_name("leave", "").unwrap(), 0.3);
        // Somebody waits by the reeds.
        let unit = c.p.unit();
        c.p.pointer(Pointer::Move(spot - Vec2::new(2.7, 1.0) * unit));
        // In a corner all of it stands a little further inwards.
        let mid = if spot.x > 1500.0 { Vec2::new(-1.02, 0.34) } else { Vec2::ZERO };
        let mut all = vec!["leave"];
        for k in 0..(60.0 / DT) as usize {
            c.step(DT);
            let now = c.p.doing();
            if all.last() != Some(&now) {
                all.push(now);
                if now == "away" {
                    // It does not stay long.
                    c.p.memory.trip = Some(Trip { from: c.now.unix - 3598.0, until: c.now.unix + 2.0, total: 3600.0, ..Trip::default() });
                }
            }
            if now == "give" {
                break;
            }
            if k as f64 * DT > 15.5 {
                let from = Vec2::new(spot.x - c.p.spot.x, c.p.spot.y - spot.y) / unit + mid;
                assert_eq!(c.seen(false, [from + NEST - Vec2::new(0.0, 0.10)].into_iter()), 255, "{all:?}, {spot}: no nest after {} s", k as f64 * DT);
            }
        }
        assert_eq!(all, ["leave", "away", "back", "give"]);
    }
}

/// From the button that brings it home until it has put down what it has for them and told them about it: not a word about the
/// clock, however often that is turned meanwhile. The first thing it says is its greeting, and there is time to read that, and
/// to answer it; then come the words about the present, which stays until those are read. After that it jokes as ever.
#[test]
fn coming_home_it_greets_them_first() {
    let of = |s: Say, w: &str| lines(s).iter().any(|l| l.0 == w);
    for home in [id::RETURN, id::EVENING, id::MORNING] {
        for (again, secs) in [(id::HOURS, 1.0), (id::HOURS, 6.0), (id::HOURS, 12.0), (id::EVENING, 6.0), (id::MORNING, 1.0), (id::MORNING, 12.0), (id::MORNING, 22.0)] {
            let what = format!("button {home}, and {again} after {secs} s");
            let mut l = Life::new(at(0, 15, 0));
            l.leaves();
            l.go(5.0);
            l.forget();
            l.p.command(home);
            let mut pressed = 0.0;
            // (Sent to bed, it gives them its present in the morning.)
            for k in 0..150 * 4 {
                if k as f64 / 4.0 == secs {
                    l.p.command(again);
                    pressed = l.now.unix;
                }
                l.step(0.25);
                if l.did("give") && l.p.doing() != "give" {
                    break;
                }
            }
            assert!(!l.said.iter().any(|w| of(Say::ClockJump, &w.1)), "{what}: {:?}", l.said);
            // Nor does it stop on its way: until it sits in its nest takes ten seconds.
            let way: Vec<f64> = l.did.iter().skip_while(|d| d.1 != "back").map(|d| d.0).take(2).collect();
            assert!(way[1] - way[0] > 8.0, "{what}: {:?}", l.did);
            if l.did("give") {
                assert!(of(Say::Back, &l.said[0].1) && of(Say::Gift, &l.said[1].1), "{what}: {:?}", l.said);
                let answer = lines(Say::Back).iter().any(|s| s.0 == l.said[0].1 && !s.1.is_empty());
                let long = |k: usize| 1.6 + 0.16 * l.said[k].1.chars().count() as f64;
                let (greets, tells) = (l.said[1].0 - l.said[0].0, l.now.unix - l.said[1].0);
                // (Whoever presses the button once more while it greets them has read it.)
                let least = if pressed > l.said[0].0 { 0.0 } else { long(0) + if answer { 2.7 } else { 0.0 } };
                assert!(greets > least && greets < long(0) + 4.0 && tells > long(1), "{what}: {greets} s, then {tells} s: {:?}", l.said);
                l.forget();
                l.p.command(id::MORNING);
                l.go(1.0);
                // (Hours in which nobody cared are no joke.)
                assert!(again == id::HOURS || l.said.iter().any(|w| of(Say::ClockJump, &w.1)), "{what}, and then once more: {:?}", l.said);
            } else {
                assert!(l.did("sleep"), "{what}: {:?}", l.did);
            }
        }
    }
}

#[test]
fn it_is_quiet_as_long_as_nobody_does_anything() {
    let mut c = Camp::new(60.0, 3600.0);
    c.cues.clear();
    let (mut slow, mut frames, n) = (0, 0.0, 30 * 600);
    for _ in 0..n {
        c.step(DT);
        let pace = c.p.pace();
        frames += pace / 30.0;
        slow += (pace <= 5.0) as usize;
    }
    assert!(c.cues.is_empty(), "{:?}", c.cues);
    assert!(slow > n * 6 / 10, "it rests for {slow} of {n} moments only");
    assert!(frames < 600.0 * 12.0, "{} pictures a second", frames / 600.0);
    assert_eq!(c.p.doing(), "away");
}

/// The outermost pixels are empty, and there is never more colour than alpha.
fn whole(p: &mut Pet, what: &str) {
    let f = p.frame();
    for (c, name) in [(f.body, "body"), (f.air, "air")] {
        let (w, h) = (c.w, c.h);
        for (x, y) in (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])) {
            assert!(c.px[y * w + x][3] == 0, "{what}: cut off at {x},{y} of {w}x{h} ({name})");
        }
        assert!(c.px.iter().all(|p| p[0].max(p[1]).max(p[2]) <= p[3]), "{what}, {name}: colour above alpha");
    }
}

/// Every wish, everywhere, at every size.
fn all_of_it(size: u8, spots: [Vec2; 2]) {
    let mut c = Camp::new(1900.0, 3600.0);
    c.p.areas.push(Area { x: 1920.0, y: -200.0, w: 1920.0, h: 1160.0, scale: 1.5 });
    c.p.settings.size = size;
    for spot in spots {
        c.p.spot = spot;
        c.p.home = spot;
        c.p.come_home();
        // Not home before all is done.
        let now = c.now.unix;
        c.p.memory.trip = Some(Trip { from: now - 1900.0, until: now + 1700.0, total: 3600.0, ..Trip::default() });
        let mut wishes = vec![id::SNACK, id::LAMP, 0, id::WRITE + 4, id::WRITE + 1, 0];
        wishes.extend([id::CALL; 6]);
        for (k, w) in wishes.into_iter().enumerate() {
            let shift = c.p.spot;
            if w == 0 {
                let sign = c.desk(SIGN);
                c.p.pointer(Pointer::Down(sign));
                c.step(DT);
                c.p.pointer(Pointer::Up(sign));
            } else {
                c.choose(w);
            }
            for i in 0..(4.6 / DT) as usize {
                c.step(DT);
                if i % 5 == 0 {
                    whole(&mut c.p, &format!("size {size}, at {shift}, wish {k} ({w}), {:.2} s", i as f64 * DT));
                }
            }
        }
    }
}
#[test]
fn nothing_is_cut_off_1() {
    all_of_it(0, [Vec2::new(5.0, 1035.0), Vec2::new(3835.0, -190.0)]);
}
#[test]
fn nothing_is_cut_off_2() {
    all_of_it(1, [Vec2::new(3835.0, 955.0), Vec2::new(5.0, 5.0)]);
}
#[test]
fn nothing_is_cut_off_3() {
    all_of_it(2, [Vec2::new(960.0, 700.0), Vec2::new(1925.0, 955.0)]);
}
