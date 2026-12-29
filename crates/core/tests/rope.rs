//! A robot plays skipping. It hears what people hear and presses when the chicks peep; what it gets is what people get.
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pet, Pointer};
use gaga_core::synth::{Cue, Sound};
use gaga_core::util::Now;

fn clock(t: f64) -> Now {
    Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }.later(t)
}

/// Where the round chip of wood is that ends the game, and the wooden key beside it: from its feet, in its picture, y down.
const CROSS: Vec2 = Vec2::new(1.94, -2.24);
const KEY: Vec2 = Vec2::new(1.10, -2.24);

struct Robot {
    pet: Pet,
    t: f64,
    /// Its presses arrive so many seconds after the moment they were meant for.
    late: f64,
    plays: bool,
    /// Where it presses, in its picture, y down, and how far beside that every press but the first is; or it does so with the space bar.
    at: Vec2,
    sways: f32,
    bar: bool,
    /// It looks first whether there is anything of ours. So many presses there have been since then, and so many of them were none for
    /// us: whatever lies behind has got them.
    looks: bool,
    presses: usize,
    lost: usize,
    due: Vec<f64>,
    heard: Vec<(f64, Cue)>,
    asks: Vec<Ask>,
}

impl Robot {
    fn new(seed: u64) -> Self {
        let mut pet = Pet::new(seed, clock(0.0));
        pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 1.0 }];
        pet.spot = Vec2::new(800.0, 640.0);
        pet.memory.born = 1.0;
        pet.begin();
        // Somebody has just used its menu: it is heard.
        pet.command(0);
        pet.play(acts::by_name("rope", "game").unwrap(), 0.3);
        Robot { pet, t: 0.0, late: 0.03, plays: true, at: Vec2::new(0.4, -0.5), sways: 0.0, bar: false, looks: false, presses: 0, lost: 0, due: vec![], heard: vec![], asks: vec![] }
    }
    fn click(&mut self) {
        if self.bar {
            self.pet.pointer(Pointer::Key);
            return;
        }
        let at = self.at + Vec2::from_angle(self.presses as f32 * 2.4) * if self.presses > 0 { self.sways } else { 0.0 };
        if self.looks {
            self.presses += 1;
            if !catches(self, at.x, at.y) {
                self.lost += 1;
                return;
            }
            if self.pet.means != Means::Touch {
                self.point(at.x, at.y);
            }
        }
        self.press(at.x, at.y);
    }
    fn press(&mut self, x: f32, y: f32) {
        let at = self.pet.spot + Vec2::new(x, y) * self.pet.unit();
        self.pet.pointer(Pointer::Down(at));
        self.pet.pointer(Pointer::Up(at));
    }
    fn step(&mut self, dt: f64) {
        self.t += dt;
        if dt > 0.12 {
            // The computer stood still, and the rope with it: it waits for that long, too.
            self.due.iter_mut().for_each(|d| *d += dt - 0.0167);
        }
        for _ in 0..self.due.iter().filter(|d| **d <= self.t).count() {
            self.click();
        }
        self.due.retain(|d| *d > self.t);
        self.pet.tick(dt as f32, clock(self.t));
        for c in self.pet.cues() {
            let at = self.t + c.delay as f64;
            // The peep to jump to has a loudness of its own (acts/rope/beat.rs). A sneeze bursts out a little later.
            let now = match c.sound {
                Sound::Peep if [0.72, 0.36].iter().any(|g| (c.gain - g).abs() < 1e-3) => Some(at),
                // On sevens a chick quacks.
                Sound::Ga if (c.pitch - 1.75).abs() < 1e-3 => Some(at),
                Sound::Sneeze => Some(at + 0.43 / c.pitch as f64),
                _ => None,
            };
            if let (true, Some(at)) = (self.plays, now) {
                self.due.push(at + self.late);
            }
            self.heard.push((at, c));
        }
        self.asks.extend(self.pet.asks());
    }
    fn run(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0).round() as usize {
            self.step(1.0 / 60.0);
        }
    }
    /// Goes on until that is true; at most for so long.
    fn until(&mut self, what: &str, secs: f64, is: impl Fn(&Robot) -> bool) {
        let end = self.t + secs;
        while !is(self) {
            assert!(self.t < end, "waited {secs} s in vain: {what}; {} jumps", self.pet.memory.jumps);
            self.step(1.0 / 60.0);
        }
    }
    fn times(&self, s: Sound) -> usize {
        self.heard.iter().filter(|h| h.1.sound == s).count()
    }
    /// In its picture, y down.
    fn point(&mut self, x: f32, y: f32) {
        let at = self.pet.spot + Vec2::new(x, y) * self.pet.unit();
        self.pet.pointer(Pointer::Move(at));
    }
    /// It stops, and what was on its way is not pressed any more.
    fn rest(&mut self) {
        self.plays = false;
        self.due.clear();
    }
    /// It has stopped, and the sign says for whom it waits.
    fn waits(&self) -> bool {
        self.pet.written()[0] == "等你回来"
    }
    /// So many games it remembers. The third within an hour is worth only half.
    fn games(&self) -> usize {
        self.pet.save().lines().filter(|l| l.starts_with("game ")).count()
    }
}

#[test]
fn a_robot_jumps_a_hundred_times() {
    let (mut sneezes, mut calls, mut quacks) = (0, 0, 0);
    for seed in 1..=4 {
        let mut r = Robot::new(seed);
        (r.late, r.pet.mood.level) = (0.02 * seed as f64, 50.0);
        r.run(1.3);
        r.click();
        r.until("a hundred", 60.0, |r| r.times(Sound::Fanfare) > 0);
        let m = &r.pet.memory;
        assert_eq!((m.jumps, m.rope_best, m.record), (100, 100, clock(0.0).date()), "seed {seed}");
        assert!((48.0..58.0).contains(&r.t), "seed {seed}: that took {} s", r.t);
        assert!((m.lag as f64 - 1000.0 * r.late).abs() < 16.0, "seed {seed}: late by {} s, learned {} ms", r.late, m.lag);
        assert!(r.asks.contains(&Ask::Save));
        assert_eq!(r.times(Sound::Trip), 0);
        sneezes += r.times(Sound::Sneeze);
        quacks += r.heard.iter().filter(|h| h.1.sound == Sound::Ga && h.1.delay > 0.0).count();
        calls += r.heard.iter().filter(|h| h.1.sound == Sound::Peep && (h.1.pitch - 1.33).abs() < 1e-3 && h.1.gain > 0.46).count();
        // Nobody asks for more: the chicks take a bow and go home.
        r.plays = false;
        r.until("the end", 14.0, |r| r.pet.doing() != "rope");
        assert!(r.pet.mood.level > 70.0, "seed {seed}: mood {}", r.pet.mood.level);
        assert!(!r.asks.contains(&Ask::Keys(true)));
    }
    assert!(sneezes > 2 && calls > 2, "patterns: {sneezes} sneezes, {calls} calls for quick ones");
    // Ten sevens in every game, but a sneeze may come in between.
    assert!((30..=40).contains(&quacks), "{quacks} sevens");
}

#[test]
fn it_goes_on_after_a_hundred_if_asked() {
    let mut r = Robot::new(5);
    r.pet.memory.rope_best = 104;
    r.run(1.3);
    r.click();
    r.until("a hundred", 75.0, |r| r.times(Sound::Fanfare) > 0);
    r.run(1.2);
    r.click();
    r.until("a hundred and twelve", 12.0, |r| r.pet.memory.jumps == 112);
    assert_eq!(r.pet.memory.rope_best, 112);
    assert_eq!(r.times(Sound::Trip), 0);
}

#[test]
fn the_first_jump_always_succeeds() {
    for k in 0..24 {
        let mut r = Robot::new(10 + k);
        r.plays = false;
        // Even while the chicks are still on their way.
        r.run(0.05 + 0.11 * k as f64);
        r.click();
        r.run(0.6);
        assert_eq!((r.pet.memory.jumps, r.times(Sound::Trip)), (1, 0), "pressed after {:.2} s", 0.05 + 0.11 * k as f64);
    }
}

#[test]
fn it_waits_while_the_pointer_is_away() {
    let mut r = Robot::new(40);
    r.point(0.4, -0.5);
    r.run(1.3);
    r.click();
    r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
    // Off to write a letter.
    r.plays = false;
    r.point(-5.0, -1.0);
    r.run(6.0);
    assert_eq!((r.pet.doing(), r.times(Sound::Trip), r.pet.memory.jumps), ("rope", 0, 12));
    r.point(0.2, -1.0);
    r.run(0.4);
    r.plays = true;
    r.click();
    r.until("twenty", 12.0, |r| r.pet.memory.jumps == 20);
    assert_eq!((r.times(Sound::Trip), r.pet.memory.rope_best), (0, 20));
    // This time nobody comes back.
    r.rest();
    r.point(-5.0, -1.0);
    r.run(8.5);
    let mood = r.pet.mood.level;
    r.until("the end", 6.0, |r| r.pet.doing() != "rope");
    assert!(mood > 70.0 && r.times(Sound::Trip) == 0, "mood {mood}");
}

/// The menu in the middle of a game: it waits, and goes on by itself after a three, two, one. It was one game, and is
/// paid for as one.
#[test]
fn the_menu_is_only_a_pause() {
    let play = |menu: bool| {
        let mut r = Robot::new(41);
        r.pet.mood.level = 40.0;
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("twenty", 16.0, |r| r.pet.memory.jumps == 20);
        if menu {
            r.pet.menu();
            r.rest();
            r.point(-1.0, 0.5);
            r.run(12.0);
            assert_eq!((r.pet.doing(), r.times(Sound::Trip), r.pet.memory.jumps, r.games()), ("rope", 0, 20, 1));
            // A click beside the menu closes it. That was not a jump.
            r.point(0.4, -0.5);
            r.pet.menu_closed();
            r.click();
            let hops = r.times(Sound::DuangFoot);
            r.run(1.7);
            assert_eq!(r.times(Sound::DuangFoot), hops, "it has not counted to the end");
            r.plays = true;
        }
        r.until("thirty", 9.0, |r| r.pet.memory.jumps == 30);
        assert_eq!(r.times(Sound::Trip), 0);
        r.rest();
        r.until("the end", 20.0, |r| r.pet.doing() != "rope");
        assert_eq!((r.games(), r.pet.memory.rope_best), (1, 30));
        r.pet.mood.level
    };
    let (straight, stopped) = (play(false), play(true));
    assert!((straight - stopped).abs() < 0.7 && straight > 55.0, "{straight} without the menu, {stopped} with it");
}

/// Something from the menu may take the place of the game. Its keyboard goes back at once, and what was won stays won.
#[test]
fn another_wish_ends_the_game_in_good_order() {
    let mut r = Robot::new(42);
    r.pet.mood.level = 40.0;
    r.point(0.4, -0.5);
    r.run(1.3);
    // The key beside the cross: now it can be played with the space bar, wherever the pointer is.
    let key = r.pet.spot + KEY * r.pet.unit();
    r.pet.pointer(Pointer::Down(key));
    r.pet.pointer(Pointer::Up(key));
    r.step(0.016);
    let keys = |r: &Robot| r.asks.iter().filter_map(|a| if let Ask::Keys(on) = a { Some(*on) } else { None }).collect::<Vec<_>>();
    assert_eq!(keys(&r), [true]);
    r.point(-5.0, -1.0);
    r.pet.pointer(Pointer::Key);
    r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
    assert_eq!(r.times(Sound::Trip), 0);
    r.pet.menu();
    r.rest();
    r.step(0.016);
    assert_eq!(keys(&r), [true, false]);
    r.pet.menu_closed();
    r.run(0.5);
    assert_eq!(keys(&r), [true, false, true]);
    // And again, but now it shall eat.
    r.pet.menu();
    r.step(0.016);
    let chicks = |r: &mut Robot| [-1.68, 1.68].iter().filter(|x| catches(r, **x, -0.3)).count();
    assert_eq!(chicks(&mut r), 2);
    r.pet.command(id::EAT);
    r.pet.menu_closed();
    // Nobody vanishes at once, but soon. (The meal comes on one side.)
    r.step(0.016);
    assert_eq!(chicks(&mut r), 2);
    r.run(0.4);
    assert!(chicks(&mut r) < 2);
    r.run(1.6);
    assert_ne!(r.pet.doing(), "rope");
    assert_eq!((keys(&r), r.games()), (vec![true, false, true, false], 1));
}

/// Whatever takes its place, and wherever that was chosen: in its menu, with a button of the page, at the clock. What the
/// game has brought counts, and it counts once.
#[test]
fn however_it_ends_it_is_paid_for() {
    let after = |what: u32, menu: bool| {
        let mut r = Robot::new(45);
        r.pet.mood.level = 40.0;
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("sixteen", 16.0, |r| r.pet.memory.jumps == 16);
        r.rest();
        if menu {
            r.pet.menu();
            r.step(0.016);
        }
        r.asks.clear();
        r.pet.command(what);
        if menu {
            r.pet.menu_closed();
        }
        r.run(3.0);
        assert!(menu || r.asks.contains(&Ask::Save), "{what}: that is not written down");
        // Back from the time machine, if it was that.
        r.pet.command(id::NOW);
        r.run(1.0);
        let m = &r.pet.memory;
        (r.pet.mood.level, (m.rope_best, m.record, r.games()))
    };
    for what in [id::EAT, id::CATCH, id::HIDE, id::QUIT, id::BED, id::HOURS, id::EVENING, id::EVE] {
        let (menu, straight) = (after(what, true), after(what, false));
        assert_eq!((menu.1, straight.1), ((16, clock(0.0).date(), 1), (16, clock(0.0).date(), 1)), "{what}");
        assert!(menu.0 > 53.0 && (menu.0 - straight.0).abs() < 0.3, "{what}: {} from its menu, {} from elsewhere", menu.0, straight.0);
    }
}

/// How far across its forehead something warm and red goes, 0 to 1: in so many of the columns of its picture there is some.
fn red(p: &mut Pet) -> f32 {
    let (u, spot) = (p.unit(), p.spot);
    let f = p.frame();
    let is = |x: i32, y: i32| {
        let (x, y) = (spot.x as i32 + x - f.x, spot.y as i32 - y - f.y);
        let inside = x >= 0 && y >= 0 && x < f.body.w as i32 && y < f.body.h as i32;
        let [r, g, b, a] = if inside { f.body.px[y as usize * f.body.w + x as usize].map(|c| c as i32) } else { [0; 4] };
        a == 255 && r > 150 && (33 * r..58 * r).contains(&(100 * g)) && 2 * b < r
    };
    let (half, low, high) = ((0.35 * u) as i32, (1.3 * u) as i32, (2.3 * u) as i32);
    (-half..half).filter(|x| (low..high).any(|y| is(*x, y))).count() as f32 / (2 * half) as f32
}

/// Whoever breaks a record ties a red headband on, and wears it for the rest of that day whenever it plays, and only then.
#[test]
fn a_record_is_worn_on_the_head() {
    let today = clock(0.0).date();
    // The least and the most there is to be seen of it within a second. (Snacks come by meanwhile; some are red, too.)
    let seen = |r: &mut Robot| (0..10).fold((1.0f32, 0.0f32), |(least, most), _| {
        r.run(0.1);
        let k = red(&mut r.pet);
        (least.min(k), most.max(k))
    });
    for game in [id::ROPE, id::CATCH] {
        for (day, worn) in [(today, true), (0, false), (clock(-86400.0).date(), false)] {
            let mut r = Robot::new(48);
            r.rest();
            r.pet.memory.record = day;
            r.pet.command(game);
            r.run(2.5);
            let (least, most) = seen(&mut r);
            assert!(if worn { least > 0.6 && most > 0.95 } else { least < 0.05 }, "{game}, a record on {day}: {least} to {most}");
            r.pet.command(id::EAT);
            r.run(0.8);
            let eats = seen(&mut r).1;
            assert!(eats < 0.05, "{game}, a record on {day}, and then a meal: {eats}");
        }
    }
    // It puts it on in the very moment, while the rope goes on.
    let mut r = Robot::new(49);
    r.pet.command(id::ROPE);
    r.pet.memory.rope_best = 12;
    r.point(0.4, -0.5);
    r.run(1.3);
    r.click();
    r.until("eleven", 14.0, |r| r.pet.memory.jumps == 11);
    let before = seen(&mut r).0;
    r.until("a record", 3.0, |r| r.pet.memory.record == today);
    r.run(0.5);
    let after = seen(&mut r).1;
    assert!(before < 0.05 && after > 0.95 && r.times(Sound::Trip) == 0, "{before}, and then {after}");
}

/// Another tab, another window, the lid of the computer: whoever comes back finds the game as it was, and after a three, two,
/// one it goes on. Nobody has tripped, and it is still the same game.
#[test]
fn nothing_goes_round_while_nobody_sees_it() {
    for (away, ticks) in [(1.5, 1), (5.0, 1), (300.0, 1), (8.0, 8), (300.0, 300)] {
        let mut r = Robot::new(46);
        // (What nobody has asked for falls silent after a while.)
        r.pet.command(id::ROPE);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
        r.rest();
        r.pet.frame();
        r.heard.clear();
        // A page stands still meanwhile; a program goes on without drawing.
        for _ in 0..ticks {
            r.step(away / ticks as f64);
        }
        r.run(1.6);
        let what = format!("{away} s away in {ticks} steps");
        assert_eq!((r.times(Sound::Tick), r.times(Sound::Trip), r.pet.memory.jumps), (3, 0, 12), "{what}");
        r.plays = true;
        r.until("twenty", 12.0, |r| r.pet.memory.jumps == 20);
        assert_eq!((r.pet.doing(), r.times(Sound::Trip), r.pet.memory.rope_best, r.games()), ("rope", 0, 20, 1), "{what}");
    }
    // Half an hour is enough: what was won stays won.
    let mut r = Robot::new(47);
    r.point(0.4, -0.5);
    r.run(1.3);
    r.click();
    r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
    r.rest();
    r.step(1900.0);
    r.run(4.0);
    assert_ne!(r.pet.doing(), "rope");
    assert_eq!((r.pet.memory.rope_best, r.games()), (12, 1));
}

/// The pointer has slipped off, and the sign has just said that it waits, when they turn to another window. Back again they see the
/// numbers, and neither a sign nor a bubble beside them.
#[test]
fn what_it_has_said_about_waiting_is_gone_when_it_counts() {
    // They are on the stage again at once, or a little later than in the window.
    for late in [0.0, 0.7] {
        let mut r = Robot::new(46);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        r.rest();
        r.point(-5.0, -1.0);
        r.run(0.8);
        r.heard.clear();
        r.step(4.0);
        r.run(late);
        assert!(r.waits() && r.times(Sound::Tick) == 0, "it does not say that it waits");
        r.point(0.2, -1.0);
        let back = r.t;
        while r.times(Sound::Tick) < 3 {
            r.step(1.0 / 60.0);
            let says = (r.pet.words(), r.pet.written()[0]);
            assert!(r.times(Sound::Tick) == 0 || says == (None, ""), "{late} s later: {says:?} hangs beside a number");
            assert!(r.t < back + 2.5, "{late} s later: it does not count");
        }
    }
}

/// The window gets narrower and lower in the middle of the game, or is another one altogether: all of them are on it as soon as
/// that. At the end it goes to where it would be standing now.
#[test]
fn the_stage_goes_along_with_the_screen() {
    let mut r = Robot::new(48);
    let home = Vec2::new(1400.0, 640.0);
    (r.pet.spot, r.pet.home) = (home, home);
    r.point(0.4, -0.5);
    r.plays = false;
    r.run(3.0);
    r.click();
    let desk = r.pet.areas[0];
    for to in [Area { w: 1000.0, ..desk }, Area { x: 300.0, w: 700.0, h: 500.0, ..desk }, desk] {
        // (Where it stood and where its home is says the program around it.)
        r.pet.areas = vec![to];
        r.run(0.6);
        let (at, u) = (r.pet.spot, r.pet.unit());
        assert!(at.x - 2.17 * u > to.x && at.x + 2.17 * u < to.x + to.w, "{to:?}: {at}");
        assert!(at.y - 3.89 * u > to.y && at.y < to.y + to.h + 1.0, "{to:?}: {at}");
    }
    r.pet.home = home - Vec2::X * 600.0;
    r.point(-9.0, 9.0);
    r.until("the end", 20.0, |r| r.pet.doing() != "rope");
    assert!(r.pet.spot.distance(home - Vec2::X * 600.0) < 0.25 * r.pet.unit(), "it went to {}", r.pet.spot);
}

/// On a page the space bar is theirs as long as they play, and never longer; nobody has to press the wooden key first. A computer
/// lends it only when that has been pressed. A telephone has none. The key says itself what it is for, to whoever comes near it; and
/// nobody sees it any more as soon as the rope goes round.
#[test]
fn the_space_bar_on_a_page_a_desktop_and_a_telephone() {
    let start = |means: Means| {
        let mut r = Robot::new(49);
        r.pet.means = means;
        r.point(-5.0, 1.0);
        r.run(1.3);
        r
    };
    let key = |r: &mut Robot| {
        let at = r.pet.spot + KEY * r.pet.unit();
        r.pet.pointer(Pointer::Down(at));
        r.pet.pointer(Pointer::Up(at));
    };
    // They have chosen it with the keyboard. The sign speaks of that from the beginning.
    let mut r = start(Means::Keys);
    r.run(0.4);
    assert_eq!(r.pet.written(), ["按空格，跳一下", "", ""]);
    let mut r = start(Means::Page);
    r.run(0.4);
    assert!(r.pet.space());
    assert_eq!(r.pet.written(), ["点一下，跳一下", "", ""]);
    r.point(KEY.x, KEY.y);
    r.run(0.3);
    assert_eq!(r.pet.written(), ["点一下，跳一下", "用空格跳", ""]);
    // The pointer is somewhere else on the page, and stays there.
    r.point(-5.0, 1.0);
    r.bar = true;
    r.run(0.3);
    assert_eq!(r.pet.written()[1], "");
    r.click();
    r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
    assert_eq!(r.times(Sound::Trip), 0);
    r.rest();
    r.run(6.5);
    assert_eq!(r.pet.written()[0], "按空格再来");
    r.pet.menu();
    assert!(!r.pet.space(), "the menu is open");
    r.pet.menu_closed();
    r.pet.hidden = true;
    assert!(!r.pet.space(), "it is hidden");
    r.pet.hidden = false;
    assert!(r.pet.space());
    r.pet.command(id::EAT);
    r.step(0.016);
    assert!(!r.pet.space(), "it eats");
    // The cross, too, gives it back at once.
    let mut r = start(Means::Page);
    let cross = r.pet.spot + CROSS * r.pet.unit();
    r.pet.pointer(Pointer::Down(cross));
    r.step(0.016);
    assert!(r.pet.doing() == "rope" && !r.pet.space(), "it packs up");

    let mut r = start(Means::Desk);
    r.point(KEY.x, KEY.y);
    r.run(0.4);
    assert_eq!(r.pet.written(), ["点一下，跳一下", "用空格跳", ""]);
    key(&mut r);
    r.point(-5.0, 1.0);
    r.run(0.8);
    // (It is golden now, and stays: with it the space bar can be given back.)
    assert_eq!(r.pet.written(), ["按空格，跳一下", "用空格跳", ""]);
    assert!(r.asks.contains(&Ask::Keys(true)));
    r.pet.pointer(Pointer::Key);
    r.run(0.5);
    assert_eq!(r.pet.written()[1], "", "nobody can press that and skip");

    let mut r = start(Means::Touch);
    r.run(0.4);
    key(&mut r);
    r.run(0.4);
    assert!(r.pet.written()[1].is_empty() && !r.asks.contains(&Ask::Keys(true)));
}

/// What to do next is on a small sign that a chick holds up, as long as it waits for that: nobody has to find out by themselves.
/// When nothing happens it hops, to be seen. Those who have played a few rounds are told only in passing. After a round it is on
/// the back of the board.
#[test]
fn what_to_do_next_is_on_a_sign() {
    let mut r = Robot::new(51);
    r.point(0.4, -0.5);
    r.rest();
    r.run(1.0);
    // How far from the top of the picture the sign begins. (Over the head of that chick there is nothing else.)
    let high = |r: &mut Robot| {
        let (spot, u) = (r.pet.spot, r.pet.unit());
        let f = r.pet.frame();
        let (x0, y0) = ((spot.x + 1.3 * u) as i32 - f.x, (spot.y - 2.0 * u) as i32 - f.y);
        (y0..f.body.h as i32).find(|y| (0..(0.7 * u) as i32).filter(|x| f.body.px[*y as usize * f.body.w + (x0 + x) as usize][3] == 255).count() > 40).unwrap_or(9999)
    };
    let mut top = [9999; 2];
    for _ in 0..220 {
        r.run(0.05);
        assert_eq!(r.pet.written()[0], "点一下，跳一下", "{:.2} s", r.t);
        let hop = (10.9..11.6).contains(&r.t);
        top[hop as usize] = top[hop as usize].min(high(&mut r));
    }
    assert!((7..14).contains(&(top[0] - top[1])), "after ten seconds it does not hop: {top:?}");
    r.click();
    r.run(0.4);
    assert_eq!(r.pet.written()[0], "");
    // Nobody jumps the second one.
    r.until("a trip", 3.0, |r| r.times(Sound::Trip) == 1);
    r.run(1.2);
    assert_eq!(r.pet.written()[0], "没事没事，再点一下");
    r.plays = true;
    r.click();
    r.until("six", 6.0, |r| r.pet.memory.jumps == 6);
    assert_eq!(r.pet.written()[0], "");
    // Off to write a letter.
    r.rest();
    r.point(-5.0, -1.0);
    r.run(1.0);
    assert_eq!(r.pet.written()[0], "等你回来");
    r.point(0.4, -0.5);
    r.plays = true;
    r.click();
    r.until("fifteen", 12.0, |r| r.pet.memory.jumps == 15);
    r.rest();
    r.until("the board", 6.0, |r| r.times(Sound::Trip) == 2);
    r.run(5.4);
    assert_eq!(r.pet.written()[0], "点一下再来");

    let mut r = Robot::new(52);
    r.pet.memory.jumps = 200;
    r.point(0.4, -0.5);
    r.rest();
    r.run(0.9);
    assert_eq!(r.pet.written()[0], "点一下，跳一下");
    r.run(1.2);
    for _ in 0..30 {
        assert_eq!(r.pet.written()[0], "", "{:.2} s", r.t);
        r.run(0.25);
    }
    r.run(2.0);
    assert_eq!(r.pet.written()[0], "点一下，跳一下", "nobody has touched anything");
}

/// The pointer lies on the stage, but whoever moved it has gone.
#[test]
fn it_does_not_wait_for_ever() {
    // In the middle of a game: it has tripped, and nobody presses again. That counts.
    let mut r = Robot::new(43);
    r.pet.mood.level = 40.0;
    r.point(0.4, -0.5);
    r.run(1.3);
    r.click();
    r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
    r.rest();
    let left = r.t;
    while r.pet.doing() == "rope" {
        r.pet.world.quiet = (r.t - left) as f32;
        r.step(1.0 / 30.0);
        assert!(r.t < left + 70.0, "still there");
    }
    assert_eq!((r.pet.memory.jumps, r.games()), (6, 1));
    // Before the first jump: it skips twice for the air, and that counts nothing.
    let mut r = Robot::new(44);
    r.point(0.4, -0.5);
    r.plays = false;
    while r.pet.doing() == "rope" {
        r.pet.world.quiet = r.t as f32;
        r.step(1.0 / 30.0);
        assert!(r.t < 72.0, "still there");
    }
    assert_eq!((r.pet.memory.jumps, r.pet.memory.rope_best, r.games()), (0, 0, 0));
}

#[test]
fn a_fall_swallows_the_presses_that_were_on_their_way() {
    let mut r = Robot::new(50);
    r.run(1.3);
    r.click();
    r.until("twenty-five", 28.0, |r| r.pet.memory.jumps == 25);
    r.plays = false;
    r.until("a fall", 2.0, |r| r.times(Sound::Trip) == 1);
    let hops = |r: &Robot| r.heard.iter().filter(|h| h.1.sound == Sound::DuangFoot && h.1.gain == 0.56).count();
    let before = hops(&r);
    for _ in 0..4 {
        r.click();
        r.run(0.15);
    }
    assert_eq!(hops(&r), before, "a press that was meant for the last round began a new one");
    // It laughs, reads the board, and wants more.
    r.run(0.8);
    r.plays = true;
    r.click();
    r.until("ten more", 12.0, |r| r.pet.memory.jumps == 35);
    assert_eq!((r.pet.memory.rope_best, r.times(Sound::Trip)), (25, 1));
}

#[test]
fn the_first_trip_is_forgiven_and_the_space_bar_does_it_too() {
    let mut r = Robot::new(60);
    r.run(1.3);
    r.pet.pointer(Pointer::Key);
    r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
    r.plays = false;
    r.run(2.5);
    // Up again; the count stays.
    r.plays = true;
    r.pet.pointer(Pointer::Key);
    r.until("nine", 6.0, |r| r.pet.memory.jumps == 9);
    assert_eq!((r.pet.memory.rope_best, r.times(Sound::Trip)), (9, 1));
}

#[test]
fn a_stutter_of_the_computer_costs_nothing() {
    let mut r = Robot::new(70);
    r.run(1.3);
    r.click();
    for k in 0..30 {
        r.run(0.77);
        r.step([0.3, 0.13, 0.9][k % 3]);
    }
    assert!(r.pet.memory.jumps > 24 && r.times(Sound::Trip) == 0, "{} jumps, {} trips", r.pet.memory.jumps, r.times(Sound::Trip));
}

/// Its feet stay on the line where it stands: only to the side does it go, and only so far that nobody is cut off by the edge of
/// the screen; or down, where there is no room over its head. Afterwards it goes back.
#[test]
fn it_finds_a_place_for_all_of_them_and_goes_back() {
    for from in [Vec2::new(90.0, 850.0), Vec2::new(1500.0, 200.0), Vec2::new(800.0, 640.0), Vec2::new(700.0, 850.0)] {
        let mut r = Robot::new(80);
        r.pet.spot = from;
        r.pet.home = from;
        r.plays = false;
        r.run(3.6);
        let (at, u) = (r.pet.spot, r.pet.unit());
        assert!(at.x > 2.17 * u && at.x < 1600.0 - 2.17 * u && at.y > 3.89 * u && at.y < 861.0, "from {from} to {at}");
        assert!(from.y < 3.90 * u || (at.y - from.y).abs() < 1.0, "from {from} to {at}: its feet leave their line");
        assert!(!(2.2 * u..1600.0 - 2.2 * u).contains(&from.x) || (at.x - from.x).abs() < 1.0, "from {from} to {at}: nobody had to move");
        r.point(0.0, -1.0);
        r.click();
        r.until("one", 1.0, |r| r.pet.memory.jumps == 1);
        r.point(-9.0, 9.0);
        r.until("the end", 16.0, |r| r.pet.doing() != "rope");
        assert!(r.pet.spot.distance(from) < 0.25 * u, "it went back to {} instead of {from}", r.pet.spot);
    }
}

/// Nothing of all that is seen is cut off by the edge of the screen (its lower one is where the shadows of their feet lie).
fn on_the_screen(r: &mut Robot, what: &str) {
    let desk = r.pet.areas[0];
    let (t, spot, u) = (r.t, r.pet.spot, r.pet.unit());
    let f = r.pet.frame();
    let (up, left) = ((desk.y as i32 - f.y).max(0) as usize, (desk.x as i32 - f.x).max(0) as usize);
    let right = ((desk.x + desk.w) as i32 - f.x).max(0) as usize;
    for c in [f.body, f.air] {
        // (But for the last breath of a soft shade.)
        let out = c.px.iter().enumerate().find(|(i, p)| p[3] > 100 && (i / c.w < up || i % c.w < left || i % c.w >= right));
        if let Some((i, p)) = out {
            let at = (Vec2::new((i % c.w) as f32 + f.x as f32, (i / c.w) as f32 + f.y as f32) - spot) / u;
            panic!("{what}, {t:.2} s: a pixel ({p:?}) at {at:.2} from its feet is off the screen");
        }
    }
}

/// Over their heads there is a count, a slip of paper beside it, and in the end a board; one of the ends throws the duck itself up
/// there. Wherever it stood before, and whatever its size: all of that is on the screen, a whole game long, however that ends.
#[test]
fn all_there_is_to_read_is_on_the_screen() {
    for size in 0..3u8 {
        for (feet, x) in [(210.0, 800.0), (260.0, 40.0), (300.0, 1560.0), (340.0, 800.0)] {
            let what = format!("size {size}, its feet at {x}, {feet}");
            let mut r = Robot::new(130 + size as u64);
            r.pet.settings.size = size;
            r.pet.memory.rope_best = 12;
            (r.pet.spot, r.pet.home) = (Vec2::new(x, feet), Vec2::new(x, feet));
            r.until("they are there", 4.0, |r| r.pet.cross().is_some());
            r.point(0.4, -0.5);
            let (mut slips, mut boards) = (0, 0);
            let mut on = |r: &mut Robot, pictures: usize| {
                for i in 0..pictures {
                    r.step(1.0 / 60.0);
                    if i % 6 == 0 {
                        on_the_screen(r, &what);
                    }
                    slips += r.pet.written()[2].starts_with("还差") as u32;
                    boards += (r.pet.written()[0] == "点一下再来") as u32;
                }
            };
            on(&mut r, 90);
            r.click();
            while r.pet.memory.jumps < 14 {
                assert!(r.t < 24.0, "{what}: {} jumps", r.pet.memory.jumps);
                on(&mut r, 8);
            }
            r.rest();
            on(&mut r, 420);
            assert!(slips > 60 && boards > 60, "{what}: {slips} pictures with the word beside the count, {boards} with the board");
        }
        for name in ENDS {
            let mut r = Robot::new(134);
            r.rest();
            r.pet.settings.size = size;
            // (It has long been where the game has taken it.)
            let spot = Vec2::new(800.0, 3.9 * [74.0, 100.0, 134.0][size as usize]);
            (r.pet.spot, r.pet.home) = (spot, spot);
            r.run(0.5);
            r.pet.play(acts::by_name("rope", &format!("end:{name}")).unwrap(), 0.0);
            r.step(1.0 / 60.0);
            for i in 0..330 {
                r.step(1.0 / 60.0);
                if i % 6 == 0 {
                    on_the_screen(&mut r, &format!("size {size}, {name}"));
                }
            }
        }
    }
}

/// However few pictures a second the computer shows: it goes all the way back, not only most of it.
#[test]
fn a_slow_computer_brings_it_home_as_well() {
    for dt in [1.0 / 60.0, 1.0 / 12.0, 0.11] {
        let mut r = Robot::new(81);
        let from = Vec2::new(110.0, 850.0);
        (r.pet.spot, r.pet.home) = (from, from);
        r.plays = false;
        r.run(3.0);
        let (at, u) = (r.pet.spot, r.pet.unit());
        assert!(at.x > from.x + 0.3 * u, "it was not taken away from there: {at}");
        let cross = at + CROSS * u;
        r.pet.pointer(Pointer::Down(cross));
        r.pet.pointer(Pointer::Up(cross));
        while r.pet.doing() == "rope" {
            r.step(dt);
        }
        assert!(r.pet.spot.distance(from) < 0.01 * u, "{dt} s from one picture to the next: it stands at {}, not at {from}", r.pet.spot);
    }
}

/// What is seen of a picture, in hundredths of it: what is there (duck, chicks, rope, props, letters), and what only lies over
/// people's desktop like a veil: soft shades, dust.
fn seen(p: &mut Pet) -> [f32; 2] {
    let f = p.frame();
    let mut n = [0; 2];
    for (b, a) in f.body.px.iter().zip(f.air.px.iter()) {
        let there = a[3] as u32 + (255 - a[3] as u32) * b[3] as u32 / 255;
        n[0] += (there > 127) as usize;
        n[1] += (6..=127).contains(&there) as usize;
    }
    n.map(|n| n as f32 * 100.0 / f.body.px.len() as f32)
}

const ENDS: [&str; 8] = ["splat", "dumpling", "butt", "fly", "moustache", "thump", "toss", "hug"];

/// They stand on people's own desktop, and nothing lies under them: no sky, no meadow, no card, not even a pale one. More than half
/// of the picture is empty at any moment, however a game goes and however it ends, and what one sees through is a few soft
/// shades and some dust.
#[test]
fn there_is_no_card_behind_them() {
    let mut most = [0.0f32; 2];
    let mut look = |r: &mut Robot, what: &str| {
        let [there, veil] = seen(&mut r.pet);
        assert!(there < 48.0 && veil < 12.0, "{what}, {:.1} s after it began: {there:.0} of a hundred pixels are taken up, and {veil:.0} are veiled", r.t);
        most = [most[0].max(there), most[1].max(veil)];
    };
    for seed in [90, 91] {
        let mut r = Robot::new(seed);
        r.pet.memory.rope_best = 12;
        r.point(0.4, -0.5);
        let mut on = |r: &mut Robot, secs: f64, what: &str| {
            for _ in 0..(secs / 0.1) as usize {
                r.run(0.1);
                look(r, what);
            }
        };
        on(&mut r, 1.5, "they come");
        r.click();
        on(&mut r, 12.0, "it skips");
        assert!(r.pet.memory.jumps > 12, "{}", r.pet.memory.jumps);
        r.point(-6.0, -1.0);
        on(&mut r, 2.0, "the hand is away");
        r.point(0.4, -0.5);
        r.click();
        r.rest();
        on(&mut r, 4.0, "it trips");
        let cross = r.pet.spot + CROSS * r.pet.unit();
        r.pet.pointer(Pointer::Down(cross));
        r.pet.pointer(Pointer::Up(cross));
        on(&mut r, 2.0, "they go");
    }
    for name in ENDS {
        let mut r = Robot::new(92);
        r.rest();
        r.pet.play(acts::by_name("rope", &format!("end:{name}")).unwrap(), 0.0);
        while r.pet.doing() == "rope" {
            r.run(0.1);
            if r.pet.doing() == "rope" {
                look(&mut r, name);
            }
        }
    }
    assert!(most[0] > 25.0 && most[1] > 0.5, "{most:?}: that was no game");
}

/// Is there something at this place that catches a press? (From its feet, y down; of the picture as it is drawn.)
fn catches(r: &mut Robot, x: f32, y: f32) -> bool {
    let at = r.pet.spot + Vec2::new(x, y) * r.pet.unit();
    let f = r.pet.frame();
    let (x, y) = (at.x as i32 - f.x, at.y as i32 - f.y);
    x >= 0 && y >= 0 && (x as usize) < f.body.w && (y as usize) < f.body.h && f.body.px[y as usize * f.body.w + x as usize][3] > 0
}

/// Put down in the middle of the screen it leaves room below its feet, and there fingers like to be, for there they hide nothing: every
/// tap is a jump, the very first one as well. Nobody else loses anything by that: a mouse goes through, the page has it back when nobody
/// has tapped for a while, and where it stands at the lower edge of the screen all is as ever.
#[test]
fn fingers_play_below_its_feet_as_well() {
    let start = |means: Means, y: f32| {
        let mut r = Robot::new(131);
        r.pet.means = means;
        (r.pet.spot.y, r.pet.home) = (y, Vec2::new(800.0, y));
        r.run(3.5);
        assert_eq!(r.pet.written()[0], "点一下，跳一下");
        r
    };
    let below = [(0.0, 0.6), (0.3, 1.0), (-1.6, 1.4), (1.5, 1.9), (0.0, 2.1)];
    for (x, y) in below {
        let mut r = start(Means::Touch, 640.0);
        (r.at, r.sways, r.looks, r.plays) = (Vec2::new(x, y), 0.06, true, true);
        r.click();
        r.until("six taps", 7.0, |r| r.presses == 6);
        r.rest();
        r.run(0.3);
        assert_eq!((r.lost, r.times(Sound::DuangFoot), r.times(Sound::Trip)), (0, 6, 0), "at {x}, {y}: taps that went through, jumps, trips");
        // It trips. There is time to read what the sign says, and to tap; then it lets go.
        r.until("a trip", 3.0, |r| r.times(Sound::Trip) == 1);
        r.run(3.0);
        assert!(catches(&mut r, x, y), "at {x}, {y}: it has tripped, and a tap goes through");
        r.run(6.0);
        assert!(!catches(&mut r, x, y), "at {x}, {y}: nobody taps, and it still keeps the page");
    }
    let mut mouse = start(Means::Desk, 640.0);
    mouse.point(0.4, -0.5);
    mouse.run(0.5);
    mouse.click();
    mouse.until("three", 6.0, |r| r.presses == 0 && r.pet.memory.jumps == 3);
    assert!(below.iter().all(|p| !catches(&mut mouse, p.0, p.1)), "a click below its feet does not get through");
    let mut low = start(Means::Touch, 860.0);
    assert!(!catches(&mut low, 0.3, 0.15) && !catches(&mut low, -1.6, 0.15), "it stands on the taskbar, and keeps what is there");
}

/// The round is over, and the strip on the board says: press once more. Whoever has played below its feet all the time does that there, and
/// at any moment while the strip is held up it begins again; so it does if they do not wait for the strip. When the board goes, the page
/// has that place back. A mouse goes through all the time.
#[test]
fn a_finger_below_its_feet_begins_the_next_round() {
    const AT: (f32, f32) = (0.2, 1.0);
    let over = |means: Means, seed: u64| {
        let mut r = Robot::new(seed);
        r.pet.means = means;
        r.run(3.5);
        r.click();
        r.until("eight", 10.0, |r| r.pet.memory.jumps == 8);
        r.rest();
        r.until("the end", 3.0, |r| r.times(Sound::Trip) == 1);
        r
    };
    let strip = |r: &Robot| r.pet.written()[0] == "点一下再来";
    for seed in 140..146 {
        // So long after the strip has come they press: at once, after as long as it takes to read all that, and at the last moment.
        for late in [-1.0, 0.1, 3.0, 4.6] {
            let mut r = over(Means::Touch, seed);
            if late < 0.0 {
                r.run(1.0);
                assert!(!strip(&r));
            } else {
                r.until("the strip", 6.0, strip);
                r.run(late);
                assert!(strip(&r), "seed {seed}: it is gone after {late} s");
            }
            assert!(catches(&mut r, AT.0, AT.1), "seed {seed}, {late} s after the strip has come: a tap below its feet goes through");
            let hops = r.times(Sound::DuangFoot);
            r.press(AT.0, AT.1);
            r.run(0.1);
            assert_eq!(r.times(Sound::DuangFoot) - hops, 1, "seed {seed}, {late} s after the strip has come: that tap was no jump");
            r.run(0.5);
            assert!(!strip(&r) && r.pet.doing() == "rope", "seed {seed}, {late} s after the strip has come: that tap has not begun a new round");
        }
        // Nobody wants to: the board goes, and with it whatever was kept down there.
        let mut r = over(Means::Touch, seed);
        r.until("the strip", 6.0, strip);
        r.until("the board goes", 6.0, |r| !strip(r));
        r.run(0.1);
        assert!(!catches(&mut r, AT.0, AT.1), "seed {seed}: they go, and still keep the page");
        let mut r = over(Means::Desk, seed);
        r.until("the strip", 6.0, strip);
        assert!(!catches(&mut r, AT.0, AT.1), "seed {seed}: a click below its feet does not get through");
    }
}

/// Between them there is nothing to be seen. While they play a press there is a jump all the same, or the window behind would get
/// it. As soon as nobody plays that window has it back: when the hand has left, when the rope has waited for a while, when the
/// round is over, when they go. Whoever stands there can still be pressed.
#[test]
fn the_middle_is_theirs_only_while_they_play() {
    // Beside the duck, on both sides, at the height of its wings, its cheeks and its feet. (The rope may be there just now.)
    const BETWEEN: [(f32, f32); 6] = [(-1.05, -1.0), (1.05, -1.0), (-1.0, -1.5), (1.0, -1.5), (-1.25, -0.7), (1.25, -0.7)];
    let free = |r: &mut Robot| BETWEEN.iter().filter(|p| !catches(r, p.0, p.1)).count();
    let holds = |r: &mut Robot| [(0.0, -0.8), (-1.62, -0.3), (1.62, -0.3)].iter().all(|p| catches(r, p.0, p.1));
    let start = |seed: u64| {
        let mut r = Robot::new(seed);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        r
    };
    let mut r = start(95);
    for i in 0..120 {
        r.run(1.0 / 60.0);
        assert_eq!(free(&mut r), 0, "picture {i} of the game");
    }
    // Far outside of them the desktop is people's own, even now.
    for (x, y) in [(-1.9, -1.5), (1.9, -1.4), (-1.5, -2.2), (0.0, 0.3), (2.2, -0.3), (-2.2, -0.3)] {
        assert!(!catches(&mut r, x, y), "a press at {x}, {y} does not get through");
    }
    // The hand goes to another window.
    r.point(-4.5, -1.0);
    r.rest();
    r.run(0.8);
    assert!(free(&mut r) >= 5 && holds(&mut r), "the hand is away: only {} of 6 places are free", free(&mut r));
    r.point(0.4, -0.5);
    r.run(0.2);
    assert_eq!(free(&mut r), 0, "the hand is back");
    // It has tripped, and nobody goes on: soon the middle is free.
    let mut r = start(96);
    r.rest();
    r.until("a trip", 3.0, |r| r.times(Sound::Trip) == 1);
    r.run(1.0);
    assert_eq!(free(&mut r), 0, "whoever has tripped wants to go on");
    r.run(6.0);
    assert_eq!(free(&mut r), 0, "whoever has tripped has a look at the sign first");
    r.run(5.0);
    // (The sign is held up over some of them, and the duck stands with its wings a little out.)
    assert!(free(&mut r) >= 4 && holds(&mut r), "it waits: only {} of 6 places are free", free(&mut r));
    // And a press on the duck goes on.
    let n = r.pet.memory.jumps;
    r.plays = true;
    r.click();
    r.until("two more", 4.0, |r| r.pet.memory.jumps >= n + 2);
    // The round is over: at once, but for the one beat in which a hand is still in the swing of it.
    r.rest();
    r.until("the end", 4.0, |r| r.times(Sound::Trip) == 2);
    r.run(1.0);
    assert!(free(&mut r) >= 4, "it is over: only {} of 6 places are free", free(&mut r));
    r.run(2.5);
    assert!(free(&mut r) >= 5 && catches(&mut r, 0.0, -0.4), "it is over: only {} of 6 places are free", free(&mut r));
    // They go.
    let mut r = start(97);
    let cross = r.pet.spot + CROSS * r.pet.unit();
    r.pet.pointer(Pointer::Down(cross));
    r.pet.pointer(Pointer::Up(cross));
    r.rest();
    for i in 0..60 {
        r.run(1.0 / 60.0);
        assert!(i < 4 || free(&mut r) >= 4, "they go, picture {i}: only {} of 6 places are free", free(&mut r));
    }
    // The menu is open.
    let mut r = start(98);
    r.pet.menu();
    r.rest();
    r.run(5.0);
    assert!(free(&mut r) >= 5, "the menu is open: only {} of 6 places are free", free(&mut r));
}

/// While they play every press on what belongs to the game is a jump: on the count and the word beside it, between the count and the
/// head, beside its shoulders, on the left as on the right, and in the moment in which one number is gone and the next one still to
/// come. And what is caught without being seen is no more than that.
#[test]
fn a_press_anywhere_among_them_is_a_jump() {
    let mut r = Robot::new(101);
    r.pet.memory.rope_best = 12;
    r.point(0.4, -0.5);
    r.run(1.3);
    r.click();
    r.until("nine", 12.0, |r| r.pet.memory.jumps == 9);
    r.run(0.2);
    let (mut most, mut slips) = (0, 0);
    // Until the record is broken.
    for i in 0..150 {
        r.step(1.0 / 60.0);
        let head = (0..15).map(|k| (0.0, -1.7 - 0.1 * k as f32));
        let beside = [(1.45, -0.7), (1.45, -1.3), (1.2, -1.7), (0.98, -2.0), (0.6, -2.25)];
        for (x, y) in head.chain(beside).chain(beside.map(|(x, y)| (-x, y))) {
            assert!(catches(&mut r, x, y), "picture {i}, {} jumps: a press at {x}, {y} goes through", r.pet.memory.jumps);
        }
        let word = r.pet.written()[2].to_string();
        if word.starts_with("还差") {
            slips += 1;
            assert!(catches(&mut r, -0.62, -2.9), "picture {i}: a press on {word} goes through");
        }
        // (At a hundred pixels for each of its units.)
        let f = r.pet.frame();
        most = most.max(f.body.px.iter().zip(&f.air.px).filter(|(b, a)| (1..=2).contains(&b[3]) && a[3] < 9).count());
    }
    assert!(slips > 30 && r.pet.memory.jumps > 11, "{slips} pictures with the word, {} jumps", r.pet.memory.jumps);
    assert!((15_000..48_000).contains(&most), "{most} pixels catch a press, and nobody sees them");
    // And it is one, in the very next picture.
    let hops = |r: &Robot| r.times(Sound::DuangFoot);
    r.rest();
    r.until("the rope is near", 2.0, |r| r.due.is_empty() && r.heard.last().is_some());
    for (x, y) in [(0.0, -2.9), (-1.4, -1.5), (1.4, -1.5)] {
        let mut r = Robot::new(102);
        r.point(x, y);
        r.run(1.3);
        r.press(x, y);
        r.step(1.0 / 60.0);
        assert_eq!(hops(&r), 1, "a press at {x}, {y} is no jump");
    }
}

/// People press once more before they have seen that it is over, or twice where once would do. Where a hand still rests that has just
/// pressed, the desktop has to wait; as soon as it moves away from there, or after a while, that is free as well.
#[test]
fn a_hand_that_goes_on_pressing_hits_nothing_behind_them() {
    // Between the duck and a chick, where nobody is.
    let (x, y) = (-1.12, -1.25);
    let over = |cross: bool| {
        let mut r = Robot::new(103);
        r.at = Vec2::new(x, y);
        r.point(x, y);
        r.run(1.3);
        r.click();
        r.until("eight", 10.0, |r| r.pet.memory.jumps == 8);
        r.rest();
        if cross {
            r.point(CROSS.x, CROSS.y);
            r.press(CROSS.x, CROSS.y);
            r.run(0.3);
        } else {
            // (After so many no trip is forgiven any more.)
            r.until("the end", 3.0, |r| r.times(Sound::Trip) == 1);
            r.run(1.6);
        }
        r
    };
    let mut r = over(false);
    assert!(catches(&mut r, x, y) && catches(&mut r, x + 0.15, y - 0.1) && !catches(&mut r, -x, y), "after the round");
    r.point(x - 0.35, y);
    r.step(1.0 / 60.0);
    assert!(!catches(&mut r, x, y), "the hand is elsewhere");
    r.point(x, y);
    r.step(1.0 / 60.0);
    assert!(!catches(&mut r, x, y), "it is back, but has not pressed");
    // After the cross it is there that it rests; and not for long.
    let mut r = over(true);
    assert!(catches(&mut r, CROSS.x, CROSS.y) && !catches(&mut r, x, y), "after the cross");
    r.run(1.2);
    assert!(!catches(&mut r, CROSS.x, CROSS.y), "they have gone, and the desktop is still not free");
}

/// Where something is to be seen in a part of its picture, looked at every `by` of its units: from `lo` to `hi`, y down.
fn solid(r: &mut Robot, lo: Vec2, hi: Vec2, by: f32) -> Vec<Vec2> {
    let (spot, u) = (r.pet.spot, r.pet.unit());
    let f = r.pet.frame();
    let [across, down] = ((hi - lo) / by).to_array().map(|n| n as usize);
    let all = (0..=down).flat_map(|y| (0..=across).map(move |x| lo + Vec2::new(x as f32, y as f32) * by));
    all.filter(|p| {
        let at = spot + *p * u - Vec2::new(f.x as f32, f.y as f32);
        at.min_element() >= 0.0 && (at.x as usize) < f.body.w && (at.y as usize) < f.body.h && f.body.px[at.y as usize * f.body.w + at.x as usize][3] == 255
    }).collect()
}

/// The sign and the board tell people to press, and so they do, wherever that is on them, or out at the edge of a chick; and there they
/// go on, in the beat of the rope, with a mouse or with a finger, and never quite on the same spot. The sign is gone as soon as the rope
/// goes round, and the chick turns with it; but every one of those presses is ours, and every one is a jump.
#[test]
fn whoever_begins_on_the_sign_or_on_the_board_goes_on_there() {
    // (Every one is heard. The first one after a trip sets the rope going, and is not counted.)
    let hops = |r: &Robot| r.times(Sound::DuangFoot);
    let sign = [Vec2::new(0.6, -1.9), Vec2::new(2.1, -0.95)];
    let things = [
        ("the sign", "点一下，跳一下", 0, 1.4, sign, 0.2),
        ("the sign after a trip", "没事没事，再点一下", 6, 1.5, sign, 0.2),
        ("the board", "点一下再来", 9, 6.0, [Vec2::new(-1.2, -3.85), Vec2::new(1.75, -1.9)], 0.3),
        ("a chick", "点一下，跳一下", 0, 1.4, [Vec2::new(-2.4, -0.7), Vec2::new(-1.8, -0.1)], 0.1),
    ];
    for (means, size) in [(Means::Desk, 1), (Means::Touch, 1), (Means::Desk, 0), (Means::Touch, 2)] {
        for (what, says, jumps, secs, [lo, hi], by) in things {
            let begin = || {
                let mut r = Robot::new(110 + jumps as u64);
                (r.pet.means, r.pet.settings.size) = (means, size);
                if jumps > 0 {
                    r.run(1.3);
                    r.click();
                    r.until("a few", 12.0, |r| r.pet.memory.jumps == jumps);
                    r.rest();
                    r.until("a trip", 3.0, |r| r.times(Sound::Trip) == 1);
                }
                r.run(secs);
                r
            };
            let mut r = begin();
            assert_eq!(r.pet.written()[0], says);
            let all = solid(&mut r, lo, hi, by);
            assert!(all.len() > 9, "{what} is not there: {all:?}");
            // (Every place at its usual size; every third for the small duck and for the large one.)
            for at in all.into_iter().step_by(if size == 1 { 1 } else { 3 }) {
                let mut r = begin();
                let (jumps, trips) = (hops(&r), r.times(Sound::Trip));
                (r.at, r.sways, r.looks, r.plays) = (at, 0.09, true, true);
                if means != Means::Touch {
                    r.point(at.x, at.y);
                }
                r.run(0.2);
                r.click();
                let from = r.t;
                while r.presses < 6 {
                    r.step(1.0 / 60.0);
                    assert!(r.t < from + 7.0, "{what} at {at:.1}, {means:?}, size {size}: it does not go on");
                }
                r.rest();
                r.run(0.3);
                let is = (r.lost, hops(&r) - jumps, r.times(Sound::Trip) - trips);
                assert_eq!(is, (0, 6, 0), "{what} at {at:.1}, {means:?}, size {size}: so many of six presses went through, so many jumps, so many trips");
            }
        }
    }
}

/// How much of the light wood of a sign is to be seen, in square duck units.
fn wood(p: &mut Pet) -> f32 {
    let u = p.unit();
    let is = |p: &&[u8; 4]| {
        let [r, g, b, a] = p.map(u32::from);
        a == 255 && (200..=250).contains(&r) && (72 * r..86 * r).contains(&(100 * g)) && (44 * r..62 * r).contains(&(100 * b))
    };
    p.frame().body.px.iter().filter(is).count() as f32 / (u * u)
}

/// It stands there with a sign: the first one, the one after a trip, or the one for somebody who has left.
fn with_a_sign(which: usize) -> Robot {
    let mut r = Robot::new(120);
    r.point(0.4, -0.5);
    r.run(1.4);
    if which > 0 {
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        r.rest();
        if which == 1 {
            r.until("a trip", 3.0, |r| r.times(Sound::Trip) == 1);
        } else {
            r.point(-5.0, -1.0);
        }
        r.run(1.5);
    }
    assert_eq!(r.pet.written()[0], ["点一下，跳一下", "没事没事，再点一下", "等你回来"][which]);
    r
}

/// Something else is chosen while a chick holds the sign up: it runs behind the duck with it. From one picture to the next there is a
/// little less of it, until nothing is left; it is not gone all at once.
#[test]
fn the_sign_is_taken_along_when_something_else_is_chosen() {
    for which in 0..3 {
        for next in [id::EAT, id::CATCH, id::BED] {
            let mut r = with_a_sign(which);
            let mut all = vec![wood(&mut r.pet)];
            r.pet.command(next);
            for _ in 0..18 {
                r.step(1.0 / 60.0);
                all.push(wood(&mut r.pet));
            }
            let least = all.iter().copied().fold(f32::MAX, f32::min);
            let most = all.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max) / (all[0] - least);
            println!("sign {which}, then {next}: {all:.2?}");
            assert!(all[0] - least > 0.2, "sign {which}, then {next}: it was not there: {all:.2?}");
            assert!(most < 0.24, "sign {which}, then {next}: {:.0} % of it is gone in one picture: {all:.2?}", 100.0 * most);
        }
    }
}

/// The cross ends it while the sign still says what to do. Nobody has to do anything any more: so that goes first, and only then the
/// chicks take their bow.
#[test]
fn the_sign_is_put_away_before_the_chicks_take_a_bow() {
    for which in 0..3 {
        let mut r = with_a_sign(which);
        r.press(CROSS.x, CROSS.y);
        let from = r.t;
        for _ in 0..90 {
            r.step(1.0 / 60.0);
            let sign = r.pet.written()[0];
            assert!(sign.is_empty() || r.t - from < 0.21, "{:.2} s after the cross a chick bows with a sign that says {sign}", r.t - from);
        }
    }
}

/// Whoever goes away in the middle of it loses nothing by that: wherever the hand goes, and in whatever moment, the rope stops, and
/// nobody has tripped.
#[test]
fn whoever_leaves_does_not_trip() {
    let away = [(-2.75, -1.0), (2.9, -0.4), (0.3, 0.75), (-5.0, -1.0), (0.0, -4.6), (4.0, 2.0)];
    for k in 0..84 {
        let mut r = Robot::new(140 + k as u64 % 5);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        // Somewhere in the next turn of the rope, or the one after that.
        r.run(k as f64 / 60.0);
        r.rest();
        let (x, y) = away[k % away.len()];
        r.point(x, y);
        r.run(2.5);
        assert_eq!((r.pet.doing(), r.times(Sound::Trip), r.waits()), ("rope", 0, true), "the hand has left for {x}, {y} {k} pictures after the sixth jump");
        r.point(0.4, -0.5);
        r.plays = true;
        r.until("two more", 7.0, |r| r.pet.memory.jumps >= 8 + k as u32 / 42);
        assert_eq!(r.times(Sound::Trip), 0, "{k}");
    }
}

/// Ended by the cross, a round has no board. So its count stays for a moment, with the best beside it; and only then the duck says
/// something to that.
#[test]
fn the_count_can_still_be_read_after_the_cross() {
    for (best, word) in [(0, "最好 12"), (30, "最好 30"), (11, "新纪录！")] {
        let mut r = Robot::new(104);
        r.pet.memory.rope_best = best;
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
        r.rest();
        r.press(CROSS.x, CROSS.y);
        let (from, mut read) = (r.t, 0.0);
        for _ in 0..90 {
            r.step(1.0 / 60.0);
            if r.pet.written()[2] == word {
                read = r.t - from;
                assert!(r.pet.words().is_none(), "it talks before that can be read: {:?}", r.pet.words());
            }
        }
        assert!((0.6..1.2).contains(&read), "{word} is there for {read:.2} s");
        assert!(r.pet.words().is_some(), "it has nothing to say to {word}");
    }
}

/// There is only a little to read at a time: besides the count never more than one of the sign, the key, a slip of paper and what the
/// duck itself says. Before the first jump there is no count: then it may be two.
#[test]
fn there_is_only_a_little_to_read_at_a_time() {
    for (seed, best, jumps) in [(105, 0, 0), (106, 9, 0), (107, 14, 300)] {
        let mut r = Robot::new(seed);
        (r.pet.memory.rope_best, r.pet.memory.jumps) = (best, jumps);
        let on = |r: &mut Robot, secs: f64| {
            for _ in 0..(secs * 60.0) as usize {
                r.step(1.0 / 60.0);
                let all: Vec<String> = r.pet.written().iter().map(|w| w.to_string()).chain(r.pet.words().map(str::to_string)).filter(|w| !w.is_empty()).collect();
                assert!(all.len() <= if r.pet.memory.jumps > jumps { 1 } else { 2 }, "seed {seed}, {:.2} s: {all:?}", r.t);
            }
        };
        // The hand is by the key, and starts it from there.
        r.point(KEY.x, KEY.y + 0.4);
        on(&mut r, 1.6);
        r.press(0.4, -0.5);
        while r.pet.memory.jumps < jumps + 16 {
            on(&mut r, 0.5);
            assert!(r.t < 24.0);
        }
        r.point(5.0, 1.0);
        on(&mut r, 2.0);
        r.point(KEY.x, KEY.y + 0.4);
        on(&mut r, 3.0);
        r.pet.menu();
        on(&mut r, 5.0);
        r.pet.menu_closed();
        on(&mut r, 3.0);
        r.rest();
        on(&mut r, 9.0);
    }
}

/// The hand is back: three, two, one, and on it goes by itself, as after the menu; whoever presses does not wait for that. If it only
/// goes by on its way elsewhere nothing happens.
#[test]
fn a_hand_that_comes_back_is_counted_in() {
    let away = || {
        let mut r = Robot::new(100);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        r.rest();
        r.heard.clear();
        r.point(-5.0, -1.0);
        r.run(1.5);
        assert!(r.waits() && r.pet.words().is_none() && r.times(Sound::Tick) == 0);
        r
    };
    let mut r = away();
    r.point(0.4, -0.5);
    r.plays = true;
    r.run(2.4);
    assert_eq!((r.times(Sound::Tick), r.times(Sound::Trip)), (3, 0));
    r.until("ten", 6.0, |r| r.pet.memory.jumps == 10);
    // With a press at once.
    let mut r = away();
    r.point(0.4, -0.5);
    r.run(0.1);
    r.plays = true;
    r.click();
    r.until("seven", 1.5, |r| r.pet.memory.jumps == 7);
    r.until("ten", 4.0, |r| r.pet.memory.jumps == 10);
    assert_eq!(r.times(Sound::Trip), 0);
    // It only goes by, and again; and then nobody comes any more.
    let mut r = away();
    for _ in 0..3 {
        r.point(0.4, -0.5);
        r.run(0.6);
        r.point(5.0, -1.0);
        r.run(1.0);
    }
    assert_eq!((r.pet.doing(), r.pet.memory.jumps, r.times(Sound::Trip)), ("rope", 6, 0));
    r.until("the end", 12.0, |r| r.pet.doing() != "rope");
    assert_eq!((r.pet.memory.rope_best, r.games()), (6, 1));
}

/// How long a hand may be off before the game waits: longer if it has slipped out only just, for nobody sees where the game ends.
/// Around all that is seen there is a hand's breadth in which nothing happens at all.
#[test]
fn a_hand_that_slips_out_for_a_moment_stops_nothing() {
    let waits = |x: f32, y: f32| {
        let mut r = Robot::new(99);
        r.point(0.4, -0.5);
        r.run(1.3);
        r.click();
        r.until("six", 8.0, |r| r.pet.memory.jumps == 6);
        let from = r.t;
        while !r.waits() && r.t < from + 3.0 {
            // (It goes on skipping, and before anybody looks its hand is out there again: only that place counts.)
            let now = r.t + 1.0 / 60.0;
            for _ in 0..r.due.iter().filter(|d| **d <= now).count() {
                r.click();
            }
            r.due.retain(|d| *d > now);
            r.point(x, y);
            r.step(1.0 / 60.0);
        }
        assert_eq!(r.times(Sound::Trip), 0);
        if r.waits() { r.t - from } else { 99.0 }
    };
    // On them, and close around them: it never waits for that.
    for (x, y) in [(1.0, -1.0), (2.1, -2.2), (2.5, -0.5), (-2.5, -1.5), (0.0, 0.5), (0.0, -3.2)] {
        assert_eq!(waits(x, y), 99.0, "a hand at {x}, {y} stops it");
    }
    // A finger's breadth further out: nearly a second. In another window: a third of one.
    let (near, far) = (waits(-2.75, -1.0), waits(-5.0, -1.0));
    assert!((0.7..1.0).contains(&near) && (0.25..0.45).contains(&far), "just outside {near:.2} s, far away {far:.2} s");
}

/// So many yellow pixels: there is nothing else like them but the chicks.
fn yellow(p: &mut Pet) -> usize {
    p.frame().body.px.iter().filter(|p| p[3] == 255 && p[0] > 235 && (170..232).contains(&p[1]) && p[2] < 120).count()
}

/// Whatever ends the game, and at whatever moment: the chicks are never cut off by the edge of the picture, do not stand there from
/// one picture to the next, and are not gone from one to the next either. They come out from behind the duck, and go back there.
#[test]
fn nobody_comes_from_nowhere_or_vanishes() {
    let whole = |p: &mut Pet, what: &str| {
        let f = p.frame();
        let (w, h) = (f.body.w, f.body.h);
        for c in [f.body, f.air] {
            let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
            assert!(edge.into_iter().all(|(x, y)| c.px[y * w + x][3] == 0), "{what}: something is cut off");
        }
    };
    type Cut = (&'static str, fn(&mut Robot));
    let cuts: [Cut; 6] = [
        ("the cross", |r| {
            let at = r.pet.spot + CROSS * r.pet.unit();
            r.pet.pointer(Pointer::Down(at));
            r.pet.pointer(Pointer::Up(at));
        }),
        ("a meal", |r| r.pet.command(id::EAT)),
        ("the other game", |r| r.pet.command(id::CATCH)),
        ("its bed", |r| r.pet.command(id::BED)),
        ("another hour", |r| r.pet.command(id::EVENING)),
        ("nothing", |_| {}),
    ];
    let mut most = 0;
    for (what, cut) in cuts {
        for after in [0.3, 0.7, 1.5, 3.0, 7.3] {
            let mut r = Robot::new(120);
            r.point(0.4, -0.5);
            let mut was = yellow(&mut r.pet);
            let mut on = |r: &mut Robot, secs: f64, from: &str| {
                for _ in 0..(secs * 60.0) as usize {
                    r.step(1.0 / 60.0);
                    if from == "a new act" && r.pet.doing() == "catch" {
                        // (There they come out again.)
                        return;
                    }
                    let now = yellow(&mut r.pet);
                    most = most.max(now);
                    assert!(now.abs_diff(was) < 1700, "{what} after {after} s, {from}: {was} yellow pixels, and in the next picture {now}");
                    was = now;
                    whole(&mut r.pet, what);
                }
            };
            on(&mut r, f64::min(after, 1.3), "they come");
            if after > 1.3 {
                r.click();
                on(&mut r, after - 1.3, "it skips");
            }
            cut(&mut r);
            r.rest();
            on(&mut r, 0.6, "a new act");
        }
    }
    assert!(most > 4000, "{most}: no chick was to be seen");
}
