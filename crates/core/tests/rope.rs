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

struct Robot {
    pet: Pet,
    t: f64,
    /// Its presses arrive so many seconds after the moment they were meant for.
    late: f64,
    plays: bool,
    /// With the space bar.
    bar: bool,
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
        Robot { pet, t: 0.0, late: 0.03, plays: true, bar: false, due: vec![], heard: vec![], asks: vec![] }
    }
    fn click(&mut self) {
        if self.bar {
            self.pet.pointer(Pointer::Key);
            return;
        }
        let at = self.pet.spot + Vec2::new(0.4, -0.5) * self.pet.unit();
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
    let key = r.pet.spot + Vec2::new(2.0, -3.09) * r.pet.unit();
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
    let wide = r.pet.frame().body.w;
    r.pet.command(id::EAT);
    r.pet.menu_closed();
    // The stage does not vanish at once, but soon.
    r.step(0.016);
    assert_eq!(r.pet.frame().body.w, wide);
    r.run(0.4);
    assert!(r.pet.frame().body.w < wide);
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

/// The pointer has slipped off the stage, and it has just said that it waits, when they turn to another window. Back again they see
/// the numbers, and no bubble before them.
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
        assert!(r.pet.words().is_some() && r.times(Sound::Tick) == 0, "it does not say that it waits");
        r.point(0.2, -1.0);
        let back = r.t;
        while r.times(Sound::Tick) < 3 {
            r.step(1.0 / 60.0);
            assert!(r.times(Sound::Tick) == 0 || r.pet.words().is_none(), "{late} s later: {:?} hangs before a number", r.pet.words());
            assert!(r.t < back + 2.5, "{late} s later: it does not count");
        }
    }
}

/// The window gets narrower and lower in the middle of the game, or is another one altogether: the stage is on it as soon as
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
        assert!(at.x - 2.9 * u > to.x && at.x + 2.9 * u < to.x + to.w, "{to:?}: {at}");
        assert!(at.y - 3.4 * u > to.y && at.y + 0.5 * u < to.y + to.h, "{to:?}: {at}");
    }
    r.pet.home = home - Vec2::X * 600.0;
    r.point(-9.0, 9.0);
    r.until("the end", 20.0, |r| r.pet.doing() != "rope");
    assert!(r.pet.spot.distance(home - Vec2::X * 600.0) < 0.25 * r.pet.unit(), "it went to {}", r.pet.spot);
}

/// On a page the space bar is theirs as long as the stage lies there, and never longer; nobody has to press the key on the
/// card first. A computer lends it only when that has been pressed, and says so. A telephone has none.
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
        let at = r.pet.spot + Vec2::new(2.0, -3.09) * r.pet.unit();
        r.pet.pointer(Pointer::Down(at));
        r.pet.pointer(Pointer::Up(at));
    };
    // They have chosen it with the keyboard. The ground speaks of that from the beginning.
    let mut r = start(Means::Keys);
    r.run(0.4);
    assert_eq!(r.pet.written(), ["按空格，跳一下", "也能跳", ""]);
    let mut r = start(Means::Page);
    r.run(0.4);
    assert!(r.pet.space());
    assert_eq!(r.pet.written(), ["点一下，跳一下", "也能跳", ""]);
    // The pointer is somewhere else on the page, and stays there.
    r.bar = true;
    r.click();
    r.until("twelve", 14.0, |r| r.pet.memory.jumps == 12);
    assert_eq!(r.times(Sound::Trip), 0);
    r.rest();
    r.run(4.0);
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
    let cross = r.pet.spot + Vec2::new(2.45, -3.09) * r.pet.unit();
    r.pet.pointer(Pointer::Down(cross));
    r.step(0.016);
    assert!(r.pet.doing() == "rope" && !r.pet.space(), "it packs up");

    let mut r = start(Means::Desk);
    r.run(0.4);
    assert_eq!(r.pet.written()[1], "点这里，就能用空格跳");
    key(&mut r);
    r.run(0.8);
    assert_eq!(r.pet.written()[1], "按空格跳");
    assert!(r.asks.contains(&Ask::Keys(true)));
    r.run(6.0);
    assert_eq!(r.pet.written()[1], "");

    let mut r = start(Means::Touch);
    r.run(0.4);
    key(&mut r);
    r.run(0.4);
    assert!(r.pet.written()[1].is_empty() && !r.asks.contains(&Ask::Keys(true)));
}

/// What to do next stands on the ground, as long as it waits for that: nobody has to find out by themselves. When nothing
/// happens it hops, to be seen. Those who have played a few rounds are told only in passing.
#[test]
fn what_to_do_next_stands_on_the_ground() {
    let mut r = Robot::new(51);
    r.point(0.4, -0.5);
    r.rest();
    r.run(1.0);
    // How far from the top of the picture the letters begin. (They are brown, and nothing else on the ground is.)
    let high = |r: &mut Robot| {
        let (spot, u) = (r.pet.spot, r.pet.unit());
        let f = r.pet.frame();
        let (x0, y0) = ((spot.x - 1.1 * u) as i32 - f.x, (spot.y + 0.05 * u) as i32 - f.y);
        let brown = |p: &[u8; 4]| p[0] < 172 && p[1] < 135 && p[2] < 90;
        (y0..f.body.h as i32).find(|y| (0..(2.2 * u) as i32).any(|x| brown(&f.body.px[*y as usize * f.body.w + (x0 + x) as usize]))).unwrap_or(9999)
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
    assert_eq!(r.pet.written()[0], "点一下，接着跳");
    r.point(0.4, -0.5);
    r.plays = true;
    r.click();
    r.until("fifteen", 12.0, |r| r.pet.memory.jumps == 15);
    r.rest();
    r.until("the board", 6.0, |r| r.times(Sound::Trip) == 2);
    r.run(3.0);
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

#[test]
fn it_finds_a_place_for_the_whole_stage_and_goes_back() {
    for from in [Vec2::new(90.0, 850.0), Vec2::new(1500.0, 200.0), Vec2::new(800.0, 640.0)] {
        let mut r = Robot::new(80);
        r.pet.spot = from;
        r.pet.home = from;
        r.plays = false;
        r.run(3.6);
        let (at, u) = (r.pet.spot, r.pet.unit());
        assert!(at.x > 2.8 * u && at.x < 1600.0 - 2.8 * u && at.y > 3.4 * u && at.y < 860.0 - 0.48 * u, "from {from} to {at}");
        r.point(0.0, -1.0);
        r.click();
        r.until("one", 1.0, |r| r.pet.memory.jumps == 1);
        r.point(-9.0, 9.0);
        r.until("the end", 16.0, |r| r.pet.doing() != "rope");
        assert!(r.pet.spot.distance(from) < 0.25 * u, "it went back to {} instead of {from}", r.pet.spot);
    }
}

/// However few pictures a second the computer shows: it goes all the way back, not only most of it.
#[test]
fn a_slow_computer_brings_it_home_as_well() {
    for dt in [1.0 / 60.0, 1.0 / 12.0, 0.11] {
        let mut r = Robot::new(81);
        let from = Vec2::new(800.0, 850.0);
        (r.pet.spot, r.pet.home) = (from, from);
        r.plays = false;
        r.run(3.0);
        let (at, u) = (r.pet.spot, r.pet.unit());
        assert!(at.y < from.y - 0.3 * u, "it was not taken away from there: {at}");
        let cross = at + Vec2::new(2.45, -3.09) * u;
        r.pet.pointer(Pointer::Down(cross));
        r.pet.pointer(Pointer::Up(cross));
        while r.pet.doing() == "rope" {
            r.step(dt);
        }
        assert!(r.pet.spot.distance(from) < 0.01 * u, "{dt} s from one picture to the next: it stands at {}, not at {from}", r.pet.spot);
    }
}
