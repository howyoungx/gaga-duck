//! Out of the egg, hello, goodbye: what is promised, whatever people do meanwhile.
use gaga_core::acts::{self, meet::Hello};
use gaga_core::glam::{vec3, Vec2};
use gaga_core::lines::{lines, Say};
use gaga_core::look;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pet, Pointer, World};
use gaga_core::synth::{Cue, Sound};
use gaga_core::util::Now;

const DT: f32 = 1.0 / 60.0;
const DAY: f64 = 86_400.0;

/// Monday, 18 January 2027, three o'clock, in China.
fn three() -> Now {
    Now { unix: 1_800_255_600.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }
}
fn at(hour: i64) -> Now {
    three().later((hour - 15) as f64 * 3600.0)
}

struct Stage {
    p: Pet,
    start: Now,
    t: f64,
    asked: Vec<Ask>,
    heard: Vec<Cue>,
    said: Vec<String>,
}

impl Stage {
    fn wake(seed: u64, now: Now, kept: Option<&str>) -> Self {
        let mut p = Pet::new(seed, now);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
        p.spot = Vec2::new(1000.0, 800.0);
        if let Some(k) = kept {
            p.load(k);
        }
        p.world = World { quiet: 1.0, typing: false, hush: false };
        p.begin();
        Stage { p, start: now, t: 0.0, asked: vec![], heard: vec![], said: vec![] }
    }
    fn egg(seed: u64) -> Self {
        Stage::wake(seed, three(), None)
    }
    /// It hatched long ago.
    fn duck(seed: u64, now: Now) -> Self {
        let kept = format!("born {}\nlast {}\n", now.unix - 1e6, now.unix - 3600.0);
        Stage::wake(seed, now, Some(&kept))
    }
    fn step(&mut self) {
        self.t += DT as f64;
        self.p.tick(DT, self.start.later(self.t));
        self.asked.extend(self.p.asks());
        self.heard.extend(self.p.cues());
        if let Some(w) = self.p.words() {
            if self.said.last().is_none_or(|l| l != w) {
                self.said.push(w.to_string());
            }
        }
    }
    fn go(&mut self, secs: f32) {
        for _ in 0..(secs / DT) as usize {
            self.step();
        }
    }
    /// They have just used its menu: for a while what it does is heard. (Left alone it makes no sound: pet.rs.)
    fn listen(&mut self) {
        self.p.command(id::LOUD + 2);
    }
    /// How long it takes until this is so.
    fn until(&mut self, most: f32, what: impl Fn(&Stage) -> bool) -> Option<f32> {
        let from = self.t;
        while !what(self) {
            if self.t - from > most as f64 {
                return None;
            }
            self.step();
        }
        Some((self.t - from) as f32)
    }
    /// A short press in the middle of the egg.
    fn press(&mut self) {
        let at = self.p.spot - Vec2::new(0.0, 0.75 * self.p.unit());
        assert!(self.p.pointer(Pointer::Down(at)), "the egg does not take the press");
        self.go(0.08);
        self.p.pointer(Pointer::Up(at));
    }
    fn born(&self) -> bool {
        self.p.memory.born > 0.0
    }
    fn whole(&mut self, what: &str) {
        let f = self.p.frame();
        for c in [f.body, f.air] {
            let (w, h) = (c.w, c.h);
            let mut edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
            assert!(edge.all(|(x, y)| c.px[y * w + x][3] == 0), "{what} is cut off");
        }
    }
}

// ---- The egg

#[test]
fn three_presses_open_the_egg_and_every_one_is_answered() {
    let mut s = Stage::egg(1);
    s.go(1.6);
    for n in 1..=3 {
        s.heard.clear();
        s.press();
        s.go(0.35);
        assert!(s.heard.iter().any(|c| c.sound == Sound::Crack), "press {n}: nothing cracks");
    }
    s.go(0.5);
    assert!(s.born() && s.asked.contains(&Ask::Save), "three presses, and it is still in there");
    let hatched = s.p.memory.born;
    assert!(s.until(9.0, |s| s.p.doing() != "egg").is_some(), "it never gets on with its life");
    assert_eq!((s.p.memory.born, s.p.pose().size), (hatched, 1.0));
    assert_eq!(s.said.len(), 1, "it says {:?}", s.said);
}

/// Nobody has to press. Twelve seconds are enough for all of it: it rocks, it cracks, it peeps out, it is there, it
/// stands, and it has said something, down to the last letter.
#[test]
fn it_is_out_and_has_spoken_within_twelve_seconds() {
    for seed in 0..12 {
        let mut s = Stage::egg(seed);
        let out = s.until(12.0, Stage::born).expect("nobody pressed, and it is in there for ever");
        assert!((4.5..5.5).contains(&out), "out after {out} seconds");
        s.until(12.0, |s| !s.said.is_empty()).expect("not a word");
        assert!(s.p.pose().size == 1.0 && s.p.pose().at.length() < 1e-3, "it speaks before it stands");
        // So fast words appear, see bubble.rs.
        let read = s.t as f32 + 0.06 * s.said[0].chars().count() as f32;
        assert!(read < 12.0, "{read} seconds until {:?} can be read", s.said[0]);
        let went = s.until(3.0, |s| s.p.doing() != "egg").expect("it never gets on with its life");
        assert!(went > 1.0, "it runs away while it speaks");
    }
}

/// So long it takes until it stands there without its shell, if somebody presses so many times, as fast as people do.
fn pressed(times: usize) -> f32 {
    let mut s = Stage::egg(2);
    s.go(1.0);
    for _ in 0..times {
        s.press();
        s.go(0.12);
    }
    s.until(12.0, |s| s.born() && s.p.pose().size > 0.99).expect("it does not come out");
    s.t as f32
}

#[test]
fn every_press_makes_it_faster() {
    let took = [0, 1, 2, 3, 4, 5].map(pressed);
    assert!(took.windows(2).all(|w| w[1] < w[0] - 0.3), "{took:?}");
    assert!(took[4] < 5.7 && took[5] < 5.0, "four presses, and it takes {took:?}");
}

/// Pinched, it goes on hatching. Lifted, it leaves its shell behind, says its first words up there, and that was that.
#[test]
fn it_can_be_lifted_out_of_its_shell() {
    for n in 0..24 {
        let mut s = Stage::egg(60 + n);
        s.p.settings.size = (n % 3) as u8;
        s.until(12.0, Stage::born);
        s.go(0.2 + 0.28 * n as f32);
        s.p.frame();
        let at = s.p.where_is(vec3(0.0, look::EYE[1] - 0.22, 0.75));
        assert!(s.p.pointer(Pointer::Down(at)), "{n}: there is nothing to take hold of");
        s.go(0.2);
        assert_eq!(s.p.doing(), "egg", "{n}: a pinch ends it");
        for i in 1..=30 {
            s.p.pointer(Pointer::Move(at - Vec2::new(0.02, 0.06) * i as f32 * s.p.unit()));
            s.step();
            if i % 3 == 0 {
                s.whole(&format!("{n}: lifted, something"));
            }
        }
        assert_eq!(s.p.doing(), "carry", "{n}: it cannot be lifted");
        s.go(0.5);
        assert_eq!((s.p.pose().size, s.said.len()), (1.0, 1), "{n}: {:?}", s.said);
        s.p.pointer(Pointer::Up(at));
        s.until(9.0, |s| s.p.doing() == "idle").expect("it does not come to rest");
        assert_eq!(s.said.len(), 1, "{n}: {:?}", s.said);
        s.whole("afterwards something");
    }
}

/// Hidden or sent away at any moment: at once. Whoever has seen it has a duck from then on; it goes on where it was.
#[test]
fn it_can_be_put_away_at_any_moment() {
    for n in 0..26 {
        for (what, ask) in [(id::HIDE, Ask::Hide), (id::QUIT, Ask::Quit)] {
            let mut s = Stage::egg(90 + n);
            s.go(0.1 + 0.47 * n as f32);
            let (was, born) = (s.p.doing(), s.born());
            s.p.command(what);
            s.go(if was == "egg" { 0.05 } else { 1.4 });
            assert!(s.asked.contains(&ask), "{:.1} s: it does not go", s.t);
            let kept = s.p.save();
            assert_eq!(Stage::wake(1, three().later(60.0), Some(&kept)).p.doing() == "egg", !born, "{:.1} s", s.t);
            s.p.hidden = true;
            s.go(30.0);
            assert_eq!(s.born(), born, "it came out while nobody could see it");
            s.p.hidden = false;
            s.p.command(id::SHOW);
            s.until(14.0, |s| s.born() && s.p.doing() != "egg").expect("it never gets on with its life");
            assert_eq!(s.p.memory.born > 0.0, true);
        }
    }
}

/// It happens only once: not behind a film, not hidden, not while nobody is there.
#[test]
fn it_does_not_hatch_unseen() {
    let alone = World { quiet: 400.0, ..World::default() };
    let film = World { quiet: 1.0, hush: true, typing: false };
    for (world, hidden) in [(alone, false), (film, false), (World::default(), true)] {
        let mut s = Stage::egg(3);
        s.go(3.6);
        (s.p.world, s.p.hidden) = (world, hidden);
        s.go(90.0);
        assert!(!s.born() && s.p.doing() == "egg", "{world:?}, hidden {hidden}: it came out");
        (s.p.world, s.p.hidden) = (World { quiet: 1.0, ..World::default() }, false);
        assert!(s.until(6.0, Stage::born).is_some());
    }
}

/// Nor before somebody who is typing: it looks out now and then, and as soon as they have a moment, out it comes.
#[test]
fn it_waits_for_whoever_has_their_hands_full() {
    let mut s = Stage::egg(5);
    s.go(4.0);
    s.p.world.typing = true;
    let mut peeps = 0;
    for _ in 0..12 {
        // What looks out through the gap is smaller than a duck.
        s.until(3.0, |s| s.p.pose().size < 0.9).expect("it has given up");
        s.until(3.0, |s| s.p.pose().size == 1.0).expect("it keeps the lid open");
        peeps += 1;
    }
    assert!(!s.born() && peeps == 12 && s.t < 30.0, "born {}, {peeps} looks in {} s", s.born(), s.t);
    s.p.world.typing = false;
    s.until(2.2, Stage::born).expect("it does not come out");
}

#[test]
fn whoever_has_not_seen_it_come_out_gets_the_egg_again() {
    let mut s = Stage::egg(4);
    s.go(4.6);
    let kept = s.p.save();
    let mut s = Stage::wake(5, three(), Some(&kept));
    assert_eq!(s.p.doing(), "egg");
    assert!(s.until(30.0, Stage::born).is_some());
    let kept = s.p.save();
    assert_ne!(Stage::wake(6, three(), Some(&kept)).p.doing(), "egg");
}

#[test]
fn the_menu_works_while_it_is_in_the_egg() {
    for (what, ask) in [(id::HIDE, Ask::Hide), (id::QUIT, Ask::Quit)] {
        let mut s = Stage::egg(7);
        s.go(3.0);
        s.p.command(what);
        s.go(0.1);
        assert!(s.asked.contains(&ask) && s.p.doing() == "egg", "{ask:?}: {:?}, {}", s.asked, s.p.doing());
    }
    // It is out, but not on its feet yet: whoever wants to feed it at once is not forgotten, and does not wait for long.
    for n in 0..8 {
        let mut s = Stage::egg(8);
        s.until(30.0, Stage::born);
        s.go(0.9 * n as f32);
        s.p.command(id::EAT);
        s.until(3.2, |s| s.p.doing() == "feed").expect("its first meal was forgotten");
        assert_eq!((s.said.len() > 0, s.p.pose().size), (true, 1.0), "{n}");
    }
}

/// Orange are its feet, and its beak, which hangs over the rim: further down nothing of the kind shows until the shell
/// falls apart.
#[test]
fn its_feet_stay_in_the_shell() {
    let mut s = Stage::egg(12);
    while !s.born() || s.p.now.unix < s.p.memory.born + 4.1 {
        s.go(0.2);
        let (spot, unit) = (s.p.spot, s.p.unit());
        let f = s.p.frame();
        let w = f.body.w;
        let row = |up: f32| (spot.y - up * unit) as usize - f.y as usize;
        let orange = f.body.px[row(0.45) * w..row(0.0) * w].iter().filter(|p| p[0] > 200 && p[1] < 170 && p[2] < 90).count();
        assert_eq!(orange, 0, "its feet show {:.1} s after it came, born {}", s.t, s.born());
    }
}

/// Splinters, the lid that is thrown away, words above it: on computers of any speed, and at every size.
#[test]
fn all_of_the_hatching_is_in_the_picture() {
    for seed in 0..9 {
        let mut s = Stage::egg(100 + seed);
        s.p.settings.size = (seed % 3) as u8;
        let dt = [1.0 / 60.0, 0.05, 0.19][seed as usize / 3];
        let mut n = 0;
        while s.p.doing() == "egg" {
            s.t += dt as f64;
            s.p.tick(dt, s.start.later(s.t));
            n += 1;
            if n % 4 == 0 || dt > 0.02 {
                s.whole(&format!("{:.2} s after it came, {dt} s from picture to picture: something", s.t));
            }
            assert!(s.t < 60.0, "it never gets on with its life");
        }
    }
}

#[test]
fn the_egg_can_be_carried_and_that_is_no_press() {
    let mut s = Stage::egg(10);
    s.go(1.3);
    let (spot, at) = (s.p.spot, s.p.spot - Vec2::new(0.0, 0.7 * s.p.unit()));
    s.heard.clear();
    s.p.pointer(Pointer::Down(at));
    for i in 1..=30 {
        s.p.pointer(Pointer::Move(at - Vec2::new(10.0, 4.0) * i as f32));
        s.step();
    }
    s.p.pointer(Pointer::Up(at - Vec2::new(300.0, 120.0)));
    s.go(0.3);
    assert!(s.p.spot.distance(spot - Vec2::new(300.0, 120.0)) < 5.0, "carried from {spot} to {}", s.p.spot);
    assert!(s.p.home.distance(s.p.spot) < 5.0, "it does not live where it was put");
    assert!(!s.heard.iter().any(|c| c.sound == Sound::Crack), "carrying cracks it");
}

/// Born in the evening: nobody wants to see it go to bed at once.
#[test]
fn its_first_half_hour_is_not_spent_in_bed() {
    let mut s = Stage::wake(11, at(23), None);
    s.until(30.0, Stage::born);
    for _ in 0..28 * 60 {
        s.t += 1.0;
        s.p.tick(0.25, s.start.later(s.t));
        assert!(!s.p.asleep() && s.p.doing() != "sleep", "in bed {} minutes after it was born", s.t / 60.0);
    }
    // Then it yawns, and waits until nobody needs the place: they take the hand off the mouse.
    s.p.world.quiet = 30.0;
    for _ in 0..15 * 60 {
        s.t += 1.0;
        s.p.tick(0.25, s.start.later(s.t));
    }
    assert!(s.p.asleep(), "it stays up all night");
}

/// But when they send it to bed, it goes, and stays there until the morning.
#[test]
fn sent_to_bed_the_newborn_goes() {
    let mut s = Stage::wake(11, at(23), None);
    s.until(30.0, Stage::born);
    s.go(8.0);
    s.p.command(id::BED);
    s.until(20.0, |s| s.p.doing() == "sleep").expect("it does not go to bed");
    for _ in 0..90 * 60 {
        s.t += 1.0;
        s.p.tick(0.25, s.start.later(s.t));
        assert!(s.p.doing() == "sleep", "up again {} minutes later", s.t / 60.0);
    }
    assert!(s.p.asleep());
}

// ---- Hello

#[test]
fn every_hello_is_short_whole_and_ends_where_it_began() {
    // To both sides on any day, and on days to remember: a flower, paper, and both of them.
    for (k, name) in Hello::names().enumerate() {
        for (side, day) in ["", "", "+30", "+Spring", "+365"].into_iter().enumerate() {
            let what = &format!("{name}{day}");
            let mut s = Stage::duck(20 + 7 * k as u64 + side as u64, three());
            s.p.settings.size = (k % 3) as u8;
            s.go(6.0);
            let spot = s.p.spot;
            s.p.play(acts::by_name("hello", what).expect(what), 0.3);
            let mut n = 0;
            while s.p.doing() == "hello" {
                s.step();
                n += 1;
                if n % 5 == 0 {
                    s.whole(what);
                }
                assert!(n < 400, "{what} does not end");
            }
            let most = if day.is_empty() { 246 } else { 306 };
            assert!((120..=most).contains(&n), "{what} takes {} seconds", n as f32 * DT);
            assert!(s.p.spot.distance(spot) < 1.0, "{what}: from {spot} to {}", s.p.spot);
            assert_eq!((s.p.pose().size, s.p.pose().at), (1.0, Vec2::ZERO), "{what} leaves it like this");
            // Paper is still sailing down.
            s.p.settings.roam = false;
            for _ in 0..if day.is_empty() { 0 } else { 16 } {
                s.go(0.1);
                s.whole(&format!("after {what} something"));
            }
        }
    }
}

/// Somebody pinches it while it jumps, or hides it, or calls it again.
/// One of them is to come running in. Whoever writes by then, or begins to while it runs, does not leave it standing half
/// the way: it ends up at home all the same.
#[test]
fn it_gets_home_even_if_somebody_writes_meanwhile() {
    let mut ran = 0;
    for seed in 0..60 {
        for from in [0.0, 0.2, 0.5, 0.9] {
            let mut s = Stage::duck(seed, three());
            let home = s.p.spot;
            let mut far = 0.0f32;
            while s.t < 6.0 {
                s.p.world.typing = s.t >= from;
                s.step();
                far = far.max(s.p.spot.distance(home));
            }
            assert!(from > 0.0 || far < 1.0, "seed {seed}: it runs about while they write");
            ran += (far > 100.0) as u32;
            assert!(s.p.spot.distance(home) < 0.5, "seed {seed}, they write from {from} s on: it stands {} from home", s.p.spot - home);
        }
    }
    assert!(ran > 20, "it came running {ran} times only: that proves nothing");
}

#[test]
fn a_hello_that_is_cut_short_stays_in_the_picture() {
    for (k, name) in Hello::names().enumerate() {
        for cut in (1 + k % 2..14).step_by(2) {
            let mut s = Stage::duck(200 + k as u64, three());
            s.go(6.0);
            s.p.play(acts::by_name("hello", &format!("{name}+365")).expect(name), 0.3);
            s.go(0.24 * cut as f32);
            match cut % 3 {
                0 => {
                    let at = s.p.spot - Vec2::new(0.0, (0.5 + s.p.pose().at.y) * s.p.unit());
                    s.p.pointer(Pointer::Down(at));
                    s.go(0.05);
                    s.p.pointer(Pointer::Up(at));
                }
                1 => s.p.command(id::HIDE),
                _ => s.p.play(acts::by_name("idle", "").expect("no idle"), 0.3),
            }
            for _ in 0..16 {
                s.go(0.034);
                s.whole(&format!("{name}, cut short after {:.2} s", 0.24 * cut as f32));
            }
        }
    }
}

/// The program is started once a day. The kinds can be told apart by what is heard.
#[test]
fn it_says_hello_in_another_way_every_day_and_mostly_without_words() {
    for (hour, kinds) in [(8, 2), (14, 3), (20, 2)] {
        let (mut kept, mut last, mut spoke) = (Stage::duck(1, at(hour)).p.save(), vec![], 0);
        let mut all: Vec<Vec<Cue>> = vec![];
        for day in 1..=12 {
            let now = at(hour).later(day as f64 * DAY);
            // It ran until an hour ago.
            let mut s = Stage::wake(day, now, Some(&format!("{kept}last {}\n", now.unix - 3600.0)));
            assert_eq!(s.p.doing(), "hello");
            s.listen();
            s.until(5.0, |s| s.p.doing() != "hello");
            assert_ne!(s.heard, last, "at {hour}: day {day} is like the day before");
            assert!(s.heard.iter().all(|c| c.gain <= 0.4), "nobody has touched it, and it is loud");
            last = s.heard.clone();
            if !all.contains(&last) {
                all.push(last.clone());
            }
            spoke += !s.said.is_empty() as u32;
            kept = s.p.save();
        }
        assert_eq!(all.len(), kinds, "at {hour}");
        assert_eq!(spoke, 4, "at {hour}: of twelve hellos so many had words");
    }
}

/// What it did last, as it remembers it (0: nothing yet).
fn way(s: &Stage) -> u32 {
    s.p.memory.hellos / 6u32.pow(5)
}

#[test]
fn it_never_says_hello_in_the_same_way_twice_in_a_row() {
    // Back at the computer, after a while of any length.
    for (minutes, times) in [(12, 6), (45, 5), (100, 4), (190, 3)] {
        let mut s = Stage::duck(80, at(10));
        s.p.settings.roam = false;
        s.go(6.0);
        let mut last = way(&s);
        for n in 1..=times {
            back_after(&mut s, minutes);
            assert_ne!(way(&s), last, "{minutes} minutes, for the {n}. time");
            last = way(&s);
        }
    }
    // Called again and again.
    let mut s = Stage::duck(81, three());
    s.go(6.0);
    let mut last = way(&s);
    for _ in 0..7 {
        s.p.command(id::SHOW);
        s.go(4.5);
        assert_ne!(way(&s), last);
        last = way(&s);
    }
    // Started after some days, again and again, at any hour.
    for hour in [8, 13, 20] {
        let (mut kept, mut last) = (Stage::duck(1, at(hour)).p.save(), 0);
        for n in 1..=8 {
            let mut s = Stage::wake(n, at(hour).later(3.0 * n as f64 * DAY), Some(&kept));
            s.go(1.0);
            assert_ne!(way(&s), last, "at {hour}, {}", s.p.doing());
            last = way(&s);
            kept = s.p.save();
        }
    }
}

/// On the last day of a year, and on the first, a calendar stands beside it. Nobody runs into that; and the new year is
/// spoken of once, when the page comes off.
#[test]
fn hello_at_the_turn_of_the_year() {
    const EVE: f64 = 347.0;
    for hour in [8, 14, 20] {
        for (later, seed) in (0..12).map(|n| (EVE + (n % 2) as f64, n)) {
            let now = at(hour).later(later * DAY);
            let kept = format!("born {}\nlast {}\nhellos {}\n", now.unix - 40.5 * DAY, now.unix - 9.0 * 3600.0, seed as u32 * 216);
            let mut s = Stage::wake(seed, now, Some(&kept));
            assert_eq!((now.day, s.p.doing()), (31 - 30 * (seed % 2) as u8, "hello"));
            for _ in 0..240 {
                s.step();
                assert!(s.p.doing() != "hello" || (s.p.spot.x - 1000.0).abs() < 60.0, "it runs into its calendar");
            }
            s.go(26.0);
            let of = |say: Say| s.said.iter().filter(|w| lines(say).iter().any(|l| l.0 == **w)).count();
            assert_eq!((of(Say::NewYear), of(Say::Midnight)), (seed as usize % 2, 0), "at {hour}, day {}: {:?}", now.day, s.said);
        }
    }
}

#[test]
fn after_more_than_a_day_it_always_has_something_to_say() {
    for seed in 0..4 {
        let kept = Stage::duck(seed, three()).p.save();
        let mut s = Stage::wake(seed, three().later(3.0 * DAY), Some(&kept));
        s.go(3.0);
        assert_eq!((s.p.doing(), s.said.len()), ("hello", 1));
        // But not when people have asked it to be quiet.
        let mut s = Stage::wake(seed, three().later(3.0 * DAY), Some(&(kept + "talk 0\n")));
        s.go(3.0);
        assert_eq!((s.p.doing(), s.said.len()), ("hello", 0));
    }
}

#[test]
fn somebody_back_at_the_computer_is_greeted_without_a_sound() {
    for minutes in [12.0, 40.0, 200.0] {
        let mut s = Stage::duck(31, at(10));
        // (Contrary as it is, it has not waited for them, now and then: tests/daily.rs.)
        s.p.settings.sass = 0;
        s.go(6.0);
        s.p.world.quiet = 60.0 * minutes;
        s.go(0.1);
        s.p.world.quiet = 0.5;
        s.go(0.1);
        assert_eq!(s.p.doing(), "hello", "after {minutes} minutes");
        s.heard.clear();
        // Not even if the first thing they do is to open its menu.
        s.listen();
        s.until(5.0, |s| s.p.doing() != "hello");
        assert!(s.heard.is_empty(), "after {minutes} minutes: {:?}", s.heard);
    }
}

/// Half an hour between two things it says of its own accord: a hello is one of them.
#[test]
fn a_hello_has_no_words_if_it_has_only_just_spoken() {
    let mut s = Stage::duck(33, three());
    (s.p.settings.roam, s.p.settings.sass) = (false, 0);
    s.go(6.0);
    assert_eq!(s.said.len(), 1, "the first hello of a new duck has words");
    let mut words = vec![];
    // Somebody goes out for a while, again and again.
    for minutes in [15, 20, 15, 60] {
        for i in 0..minutes * 60 {
            s.t += 1.0;
            s.p.world.quiet = i as f32;
            s.p.tick(0.25, s.start.later(s.t));
        }
        // It would be its turn to speak every time.
        s.p.memory.hellos = 0;
        s.said.clear();
        s.p.world.quiet = 0.5;
        s.go(5.0);
        words.push(s.said.len());
    }
    assert_eq!(words, [0, 1, 0, 1]);
}

#[test]
fn it_looks_up_when_the_film_is_over() {
    for (minutes, hello) in [(2.0, false), (90.0, true)] {
        let mut s = Stage::duck(32, three());
        s.go(8.0);
        s.p.world.hush = true;
        s.go(0.1);
        for _ in 0..(minutes * 60.0) as usize {
            s.t += 1.0;
            s.p.tick(0.25, s.start.later(s.t));
        }
        s.p.world.hush = false;
        s.go(0.1);
        assert_eq!(s.p.doing() == "hello", hello, "after {minutes} minutes of film");
    }
}

// ---- Days to remember

/// The `n`th day of its life, or the one `later` days after our Monday; it ran until an hour before.
fn day(seed: u64, n: u32, later: f64) -> Stage {
    let now = three().later(later * DAY);
    let kept = format!("born {}\nlast {}\n", now.unix - (n - 1) as f64 * DAY, now.unix - 3600.0);
    Stage::wake(seed, now, Some(&kept))
}
/// Saturday, 6 February 2027: the first day of the year of the goat.
const SPRING: f64 = 19.0;

fn of_spring(words: &str) -> bool {
    lines(Say::Spring).iter().any(|l| l.0 == words)
}
/// Somebody is away from the computer for so many minutes, and is greeted.
fn back_after(s: &mut Stage, minutes: usize) {
    s.p.settings.sass = 0;
    for i in 0..minutes * 60 {
        s.t += 1.0;
        s.p.world.quiet = i as f32;
        s.p.tick(0.25, s.start.later(s.t));
    }
    s.p.world.quiet = 0.5;
    // It opens one eye first.
    s.until(3.0, |s| s.p.doing() == "hello").expect("nobody is greeted");
    s.go(5.0);
}

#[test]
fn the_first_hello_of_a_day_to_remember_says_which_one_it_is() {
    for (n, later) in [(7, 0.0), (30, 0.0), (100, 0.0), (365, 0.0), (730, 0.0), (12, SPRING), (30, SPRING)] {
        for seed in 0..3 {
            let mut s = day(50 + seed, n, later);
            let right = |w: &str| if n == 12 { of_spring(w) } else { w.contains(&n.to_string()) && !w.contains('%') };
            s.go(4.5);
            assert!(s.said.len() == 1 && right(&s.said[0]), "day {n}, {later} later: {:?}", s.said);
            // Once: neither when it is called, nor when the program starts again.
            s.until(12.0, |s| s.p.words().is_none());
            s.said.clear();
            for _ in 0..6 {
                s.p.command(id::SHOW);
                s.go(5.0);
            }
            let kept = s.p.save();
            let mut again = Stage::wake(seed, s.start.later(600.0), Some(&kept));
            again.go(4.5);
            s.said.extend(again.said);
            assert!(!s.said.iter().any(|w| right(w)), "day {n}, {later} later, again: {:?}", s.said);
        }
    }
}

/// Its days begin at five: whoever is still up at one, and calls it, has not used up the first hello of the morning.
#[test]
fn a_hello_at_night_belongs_to_the_day_before() {
    let one = three().later(10.0 * 3600.0);
    let kept = format!("born {}\nlast {}\ngreeted {}\n", one.unix - 29.0 * DAY, one.unix - 600.0, three().date());
    let mut s = Stage::wake(73, one, Some(&kept));
    s.p.command(id::UP);
    s.until(30.0, |s| s.p.doing() == "idle").expect("it does not get up");
    s.p.command(id::SHOW);
    s.go(5.0);
    assert!(!s.said.iter().any(|w| w.contains("30")), "at night: {:?}", s.said);
    let kept = s.p.save();
    let mut s = Stage::wake(73, one.later(8.0 * 3600.0), Some(&kept));
    s.go(4.5);
    assert!(s.said.iter().any(|w| w.contains("30")), "in the morning: {:?}", s.said);
}

/// Paper and flowers make no noise, and other days have none of them.
#[test]
fn a_day_to_remember_sounds_like_any_other() {
    for seed in 0..4 {
        let heard = [29, 30, 365].map(|n| {
            let mut s = day(60 + seed, n, 0.0);
            s.listen();
            s.go(4.5);
            s.heard
        });
        assert!(!heard[0].is_empty() && heard[0] == heard[1] && heard[0] == heard[2], "{heard:?}");
    }
}

#[test]
fn what_nobody_could_listen_to_is_said_later_that_day() {
    // Somebody is typing when the program starts.
    let mut s = day(70, 30, 0.0);
    s.p.world.typing = true;
    s.go(6.0);
    assert!(s.said.is_empty(), "somebody types, and it says {:?}", s.said);
    s.p.world.typing = false;
    s.go(8.0);
    assert!(s.said.iter().any(|w| w.contains("30")), "{:?}", s.said);

    // It has just said something else.
    let mut s = day(71, 100, 0.0);
    s.p.world.typing = true;
    s.go(6.0);
    s.p.world.typing = false;
    s.p.say(Say::Chat);
    s.go(1.0);
    s.said.clear();
    back_after(&mut s, 12);
    assert!(!s.said.iter().any(|w| w.contains("100")), "two bubbles within a quarter of an hour: {:?}", s.said);
    back_after(&mut s, 40);
    assert!(s.said.iter().any(|w| w.contains("100")), "{:?}", s.said);
}

/// Whoever wants it quiet sees the flower, and reads nothing.
#[test]
fn without_words_the_flower_blooms_all_the_same() {
    let bright = |s: &mut Stage| {
        let f = s.p.frame();
        f.body.px.iter().filter(|p| p[0] > 230 && p[1] < 190 && p[2] > 130 && p[3] == 255).count()
    };
    let most = [29, 30].map(|n| {
        let now = three();
        let kept = format!("born {}\nlast {}\ntalk 0\n", now.unix - (n - 1) as f64 * DAY, now.unix - 3600.0);
        let mut s = Stage::wake(72, now, Some(&kept));
        let mut most = 0;
        for _ in 0..50 {
            s.go(0.1);
            most = most.max(bright(&mut s));
        }
        assert!(s.said.is_empty());
        most
    });
    assert!(most[1] > most[0] + 300, "pink pixels without and with a flower: {most:?}");
}

// ---- Goodbye

/// The duck is gone in no time. Its last words can be read: they are there at once, down to the last letter, and hang
/// there until it has gone, in nobody's way. (Then the window fades for 0.2 s, see crates/win/src/app.rs. That makes less than
/// a second, with what Windows needs for its menu.)
#[test]
fn goodbye_takes_no_time_and_can_be_read() {
    for (what, ask, gone, most) in [(id::QUIT, Ask::Quit, 0.64, 0.76), (id::HIDE, Ask::Hide, 0.7, 0.76)] {
        for seed in 0..8 {
            let mut s = Stage::duck(40 + seed, three());
            s.p.settings.roam = false;
            s.go(12.0);
            // (It may be busy with its accounts just then, and that has words, too.)
            s.until(30.0, |s| s.p.doing() == "idle" && s.p.words().is_none()).expect("it does not come to rest");
            s.asked.clear();
            s.said.clear();
            s.p.command(what);
            let ink = |s: &mut Stage| s.p.frame().air.px.iter().filter(|p| p[3] == 255 && p[0] < 0x70 && p[1] < 0x58 && p[2] < 0x48).count();
            // By now the bubble has popped up and hangs still.
            s.go(0.4);
            let early = ink(&mut s);
            let left = 0.4 + s.until(3.0, |s| s.p.pose().size == 0.0).expect("it stays");
            assert!(left <= gone, "{ask:?}: there for {left} seconds");
            // (The next picture is the first without it.)
            s.go(0.02);
            let left = left + 0.02;
            let late = ink(&mut s);
            assert!(early > 150 && early.abs_diff(late) < late / 8, "{ask:?}: {early} dark pixels of {late} at first");
            assert!(s.p.frame().body.px.iter().all(|p| p[3] == 0), "its words are in the way");
            assert!(s.p.words().is_some() && !s.asked.contains(&ask), "nobody can read that");
            let all = left + s.until(3.0, |s| s.asked.contains(&ask)).expect("it is kept");
            assert!((0.7..=most).contains(&all), "{ask:?} after {all} seconds");
            assert_eq!((s.asked.iter().filter(|a| **a == ask).count(), s.said.len()), (1, 1), "{ask:?}, {seed}: {:?} {:?}", s.asked, s.said);
        }
        // Without words it does not wait.
        let mut s = Stage::duck(41, three());
        s.go(6.0);
        s.p.world.typing = true;
        s.p.command(what);
        let t = s.until(3.0, |s| s.asked.contains(&ask)).expect("it is kept");
        assert!(t <= gone + 0.05, "{ask:?} after {t} seconds, without a word");
        // In a hurry: at once, whether it still waves, or only its words are left.
        for wait in [0.2, 0.69] {
            let mut s = Stage::duck(41, three());
            s.go(6.0);
            s.p.command(what);
            s.go(wait);
            assert!(!s.asked.contains(&ask));
            s.p.command(what);
            s.go(0.05);
            assert!(s.asked.contains(&ask), "asked twice for {ask:?}");
        }
    }
}

/// On a phone there is nothing in the lower right corner that would bring it back.
#[test]
fn it_speaks_of_that_corner_only_where_there_is_something() {
    let corner = |means: Means| (0..14).filter(|seed| {
        let mut s = Stage::duck(80 + seed, three());
        s.p.means = means;
        s.go(3.0);
        s.p.command(id::HIDE);
        s.go(0.2);
        s.p.words().expect("it goes without a word").contains("右下角")
    }).count();
    assert_eq!(corner(Means::Touch), 0);
    assert!(corner(Means::Desk) > 0);
}

/// Fingers that hold it while it goes are empty then. Called again, it can be pinched as before.
#[test]
fn it_slips_out_of_the_fingers_when_it_goes() {
    for what in [id::HIDE, id::QUIT] {
        for n in 0..10 {
            let mut s = Stage::duck(47, three());
            s.go(6.0);
            s.p.command(what);
            s.go(0.1 * n as f32);
            s.p.frame();
            let at = s.p.spot - Vec2::new(0.0, 0.7 * s.p.unit());
            let took = s.p.pointer(Pointer::Down(at));
            assert!(took || n > 5, "{what}, {n}: it cannot be pinched");
            // The window is gone, and with it the end of the press.
            s.go(2.0);
            s.p.command(id::SHOW);
            s.until(8.0, |s| s.p.doing() == "idle").expect("it does not come back");
            let p = s.p.pose();
            assert!([p.hips, p.lean, p.head, p.crane].iter().all(|v| v.is_finite()) && p.size == 1.0, "{what}, {n}: {p:?}");
            s.p.frame();
            assert!(s.p.pointer(Pointer::Down(at)), "{what}, {n}: there is nothing to take hold of");
            s.go(0.2);
            assert!(s.p.pointer(Pointer::Up(at)));
        }
    }
}

/// Hidden, shown, not hidden after all, shown while it goes: in the end there is a whole duck.
#[test]
fn it_never_stays_invisible() {
    // Hidden for a while, then called.
    let mut s = Stage::duck(42, three());
    s.go(6.0);
    s.p.command(id::HIDE);
    s.until(2.0, |s| s.asked.contains(&Ask::Hide));
    s.p.hidden = true;
    for _ in 0..100 {
        s.go(0.2);
        assert_eq!(s.p.pose().size, 0.0, "it comes back while it is hidden");
    }
    s.p.command(id::SHOW);
    s.p.hidden = false;
    let t = s.until(5.0, |s| s.p.pose().size > 0.9).expect("called, and there is no duck");
    assert!(t < 2.5 && s.p.doing() == "hello");
    // Taken away while it stood there: called, it comes out of nothing, and does not flash up before.
    let mut s = Stage::duck(45, three());
    s.go(6.0);
    s.p.hidden = true;
    s.go(5.0);
    assert_eq!(s.p.pose().size, 1.0);
    s.p.command(id::SHOW);
    s.step();
    s.p.hidden = false;
    for _ in 0..5 {
        assert!(s.p.pose().size < 0.05, "it flashes up");
        s.step();
    }
    s.go(1.0);
    assert_eq!(s.p.doing(), "hello");
    // Called while it still waves goodbye, it stays.
    let mut s = Stage::duck(46, three());
    s.go(6.0);
    s.p.command(id::HIDE);
    s.go(0.3);
    s.p.command(id::SHOW);
    s.go(3.0);
    assert!(!s.asked.contains(&Ask::Hide), "called back, it goes all the same");
    // And what it has said on its way out goes with that.
    for (what, wait) in [(id::HIDE, 0.2), (id::HIDE, 0.5), (id::HIDE, 0.69), (id::QUIT, 0.3), (id::QUIT, 0.65)] {
        let mut s = Stage::duck(48, three());
        s.go(6.0);
        s.p.command(what);
        s.go(wait);
        let bye = s.p.words().expect("it goes without a word").to_string();
        s.p.command(id::SHOW);
        s.go(0.35);
        assert!(s.p.words().is_none_or(|w| w != bye), "{what}, called after {wait} s: it is there again, and still says {bye}");
    }
    // Nobody hides it, nobody ends the program; or somebody calls it while it is going.
    for call in [None, Some(0.3), Some(0.69), Some(0.95), Some(1.5)] {
        for what in [id::HIDE, id::QUIT] {
            let mut s = Stage::duck(43, three());
            s.go(6.0);
            s.p.command(what);
            if let Some(t) = call {
                s.go(t);
                s.p.command(id::SHOW);
            }
            s.go(8.0);
            assert_eq!((s.p.pose().size, s.p.doing() == "bye"), (1.0, false), "{what}, called {call:?}");
        }
    }
    // Shown by the shell, without a word to it.
    let mut s = Stage::duck(44, three());
    s.go(6.0);
    s.p.command(id::HIDE);
    s.go(1.0);
    s.p.hidden = true;
    s.go(5.0);
    s.p.hidden = false;
    s.go(5.0);
    assert_eq!((s.p.pose().size, s.p.doing() == "bye"), (1.0, false));
}
