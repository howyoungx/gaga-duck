//! Reading together: a hand turns the pages, what is on them stands up, and the duck takes it for real.
mod common;
use common::{at, clock, Life};
use gaga_core::acts::together::{find, BALK, DEEDS};
use gaga_core::acts::by_name;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pointer};
use gaga_core::synth::{Cue, Sound};
use gaga_core::util::Rng;

const STEP: f64 = 1.0 / 60.0;

/// A duck, and all that is heard of it.
struct Reader {
    l: Life,
    heard: Vec<Cue>,
}

impl Reader {
    /// In the afternoon, and in good spirits; it has read with them so often.
    fn new(times: u32) -> Self {
        let mut l = Life::new(at(0, 15, 0));
        l.p.mood.set(60.0);
        l.go(3.0);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        let d = &mut l.p.memory.deeds[find("read").unwrap()];
        (d.times, d.far) = (times, 6 * times);
        l.forget();
        Reader { l, heard: vec![] }
    }
    /// People have opened the menu and chosen it, and this is how it goes (names of drawings, of what happens midway, of endings).
    fn with(mut self, how: &str) -> Self {
        self.l.p.menu();
        self.l.p.menu_closed();
        self.l.p.play(by_name("do", how).unwrap(), 0.3);
        self
    }
    fn step(&mut self) {
        let l = &mut self.l;
        l.now = clock(l.now.unix + STEP);
        l.p.tick(STEP as f32, l.now);
        self.heard.extend(l.p.cues());
        l.asked.extend(l.p.asks());
        let words = l.p.words().map(str::to_string);
        if words.is_some() && l.said.last().map(|w| &w.1) != words.as_ref() {
            l.said.extend(words.map(|w| (l.now.unix, w)));
        }
    }
    fn go(&mut self, secs: f64) {
        for _ in 0..(secs / STEP).round() as usize {
            self.step();
        }
    }
    /// Until it is so; gives how long that took.
    fn until(&mut self, most: f64, what: &str, is: impl Fn(&mut Self) -> bool) -> f64 {
        let start = self.l.now.unix;
        while !is(self) {
            assert!(self.l.now.unix - start < most, "{what}: waited {most} s in vain, it does {} and has said {:?}", self.l.p.doing(), self.l.said);
            self.step();
        }
        self.l.now.unix - start
    }
    /// A place of the stage, in pixels: duck units to the right of its feet, and above them.
    fn px(&self, x: f32, y: f32) -> Vec2 {
        self.l.p.spot + Vec2::new(x, -y) * self.l.p.unit()
    }
    fn click(&mut self, x: f32, y: f32) {
        let at = self.px(x, y);
        self.l.p.pointer(Pointer::Down(at));
        self.go(0.07);
        self.l.p.pointer(Pointer::Up(at));
    }
    /// A click on the duck itself: that is felt where it is seen.
    fn poke(&mut self, x: f32, y: f32) {
        self.l.p.frame();
        self.click(x, y);
    }
    /// From here to there, in so many seconds.
    fn drag(&mut self, from: (f32, f32), to: (f32, f32), secs: f64) {
        let (a, b) = (self.px(from.0, from.1), self.px(to.0, to.1));
        self.l.p.pointer(Pointer::Down(a));
        let n = (secs / STEP).ceil();
        for i in 1..=n as usize {
            self.l.p.pointer(Pointer::Move(a.lerp(b, i as f32 / n as f32)));
            self.step();
        }
        self.l.p.pointer(Pointer::Up(b));
    }
    fn wheel(&mut self, x: f32, y: f32, by: f32) -> bool {
        let at = self.px(x, y);
        self.l.p.pointer(Pointer::Wheel(at, by))
    }
    /// So many leaves have gone over, on or back.
    fn turned(&self) -> usize {
        self.heard.iter().filter(|c| c.sound == Sound::Rustle && c.gain == 0.75).count()
    }
    fn times(&self, sound: Sound) -> usize {
        self.heard.iter().filter(|c| c.sound == sound).count()
    }
    fn reads(&self) -> bool {
        self.l.p.together() == find("read")
    }
    /// It has said one of the lines for this.
    fn said(&self, occasion: &str) -> usize {
        let all = DEEDS[find("read").unwrap()].says.iter().find(|s| s.0 == occasion).unwrap().1;
        self.l.said.iter().filter(|w| all.contains(&w.1.as_str())).count()
    }
    /// How far open its eyes are: the one that is less, and the other one.
    fn eyes(&self) -> [f32; 2] {
        let [a, b] = self.l.p.pose().face.eye.map(|e| e.upper);
        [a.min(b), a.max(b)]
    }
    /// How much of this part of the stage (duck units to the right of its feet, and above them) looks like that (square units).
    fn seen(&mut self, x: std::ops::Range<f32>, y: std::ops::Range<f32>, is: fn([i32; 3]) -> bool) -> f32 {
        let (u, spot) = (self.l.p.unit(), self.l.p.spot);
        let f = self.l.p.frame();
        let (from, wide) = (Vec2::new(f.x as f32, f.y as f32) - spot, f.body.w);
        let there = |i: usize| (from + Vec2::new((i % wide) as f32, (i / wide) as f32)) / u;
        f.body.px.iter().enumerate().filter(|(i, p)| p[3] > 200 && x.contains(&there(*i).x) && y.contains(&-there(*i).y) && is([p[0], p[1], p[2]].map(i32::from))).count() as f32 / (u * u)
    }
    /// From page to page, as far as this one.
    fn leaf_to(&mut self, page: usize) {
        self.until(3.0, "the book is open", |r| r.open());
        for _ in 0..page {
            self.click(ON.0, ON.1);
            self.go(0.45);
        }
    }
    /// The book takes the wheel: it is open, and pages can be turned. (Half a notch turns none.)
    fn open(&mut self) -> bool {
        self.wheel(0.3, 0.3, -0.01)
    }
    /// How much of the picture is as blue as the fish and the book are, and the duck is nowhere (square units).
    fn blue(&mut self) -> f32 {
        let u = self.l.p.unit();
        self.l.p.frame().body.px.iter().filter(|p| p[3] > 200 && p[2] as i32 > p[0] as i32 + 18).count() as f32 / (u * u)
    }
}

/// The right half of the open book, and the left one.
const ON: (f32, f32) = (0.36, 0.22);
const BACK: (f32, f32) = (-0.36, 0.22);

/// The orange of its feet and its beak; the red of the ribbon; the yellow of the corn.
fn orange([r, g, b]: [i32; 3]) -> bool {
    r > 225 && (95..172).contains(&g) && b < 90
}
fn ribbon([r, g, b]: [i32; 3]) -> bool {
    (195..246).contains(&r) && r - g > 52 && (g - b).abs() < 18 && b > 105
}
fn corn([r, g, b]: [i32; 3]) -> bool {
    r > 235 && (182..226).contains(&g) && (50..120).contains(&b)
}

/// A click, the corner, any other way across, the wheel, a finger: all of them turn a page, on or back; there is none before the first.
#[test]
fn every_hand_turns_a_page() {
    type Way = (&'static str, fn(&mut Reader, f32));
    let ways: [Way; 5] = [
        ("a click", |r, way| r.click(0.36 * way, 0.22)),
        ("the corner", |r, way| r.drag((0.52 * way, -0.02), (-0.30 * way, 0.12), 0.35)),
        ("a wipe", |r, way| r.drag((0.24 * way, 0.25), (-0.20 * way, 0.25), 0.12)),
        ("a notch of the wheel", |r, way| assert!(r.wheel(0.1, 0.3, -way))),
        ("a touchpad", |r, way| {
            for _ in 0..8 {
                assert!(r.wheel(-0.2, 0.3, -0.13 * way));
                r.step();
            }
        }),
    ];
    for (what, turns) in ways {
        for means in [Means::Desk, Means::Touch] {
            let mut r = Reader::new(0);
            r.l.p.means = means;
            let mut r = r.with("read,umbrella");
            r.go(2.6);
            turns(&mut r, -1.0);
            r.go(0.5);
            assert_eq!(r.turned(), 0, "{what}: there is nothing before the first page");
            turns(&mut r, 1.0);
            r.go(0.5);
            assert_eq!(r.turned(), 1, "{what}");
            r.go(2.5);
            assert_eq!(r.said("read.umbrella"), 1, "{what}: {:?}", r.l.said);
            turns(&mut r, -1.0);
            r.go(0.6);
            assert_eq!(r.turned(), 2, "{what}: and back");
            turns(&mut r, -1.0);
            r.go(0.5);
            assert_eq!(r.turned(), 2, "{what}: that was the first one");
        }
    }
}

/// The wheel is for the book as long as the pointer is on that. Everywhere else, and once the book is shut, it scrolls what lies behind.
#[test]
fn beside_the_book_the_wheel_is_not_ours() {
    let mut r = Reader::new(0).with("read,umbrella+hat");
    assert!(!r.wheel(0.3, 0.3, -1.0), "there is no book yet");
    r.go(2.6);
    for (x, y) in [(0.0, 1.5), (1.4, 0.3), (-1.4, 0.3), (0.0, 2.6), (0.3, -0.6), (0.0, 1.0)] {
        assert!(!r.wheel(x, y, -1.0), "{x} {y}");
    }
    r.go(0.5);
    assert_eq!(r.turned(), 0);
    r.until(40.0, "it shuts the book", |r| r.times(Sound::Crunch) > 0);
    assert!(!r.wheel(0.3, 0.3, -1.0), "it is shut");
}

/// Nobody stops with the notch that turns the last page. The rest of that flick is for the book as well, though it is shut by then:
/// the page behind does not run away under their hand. Once the wheel has rested, it scrolls that again.
#[test]
fn the_rest_of_a_flick_of_the_wheel_is_for_the_book() {
    let mut r = Reader::new(0).with("read,umbrella+hat");
    r.go(2.6);
    let mut shut = 0;
    while r.times(Sound::Crunch) == 0 {
        assert!(r.wheel(0.3, 0.3, -1.0), "after {} pages", r.turned());
        shut += (r.times(Sound::Thud) > 1) as u32;
        r.go(0.25);
        assert!(r.reads() && r.turned() < 12);
    }
    assert!(shut > 0, "it was shut meanwhile");
    r.go(0.6);
    assert!(!r.wheel(0.3, 0.3, -1.0), "it has rested");
}

/// It has just said something about a page when they turn that: it is still there for a second when all of it is there, or something else is
/// said about the next one by then.
#[test]
fn what_it_says_about_a_page_can_be_read() {
    let mut l = Life::new(at(0, 15, 0));
    let (mut all, mut short) = (0, vec![]);
    for seed in 0..40 {
        l.again(at(0, 15, 0), None);
        l.p.mood.set(60.0);
        l.go(3.0);
        l.p.rng = Rng::new(seed);
        l.p.memory.deeds[find("read").unwrap()].times = 3;
        l.forget();
        let mut r = Reader { l, heard: vec![] }.with("read");
        r.until(3.0, "the book is open", |r| r.open());
        // Each time so long after something has begun to be said the page goes over.
        let (mut was, mut since) = (None::<String>, 0.0);
        for _ in 0..(20.0 / STEP) as usize {
            let now = r.l.p.words().map(str::to_string);
            if now != was {
                // (Whoever has another sentence before them does not miss the last one.)
                if let Some(w) = was.take().filter(|_| now.is_none()) {
                    all += 1;
                    if since < 1.8 + 0.2 - 0.03 {
                        short.push((seed, w, since));
                    }
                }
                (was, since) = (now, 0.0);
            }
            since += STEP;
            if was.is_some() && (since - 0.1 * (seed % 8) as f64 - 0.3).abs() < 0.5 * STEP {
                r.wheel(ON.0, ON.1, -1.0);
            }
            r.step();
        }
        l = r.l;
    }
    assert!(all > 60 && short.is_empty(), "{} of {all}: {short:?}", short.len());
}

/// A click does not have to wait for the last page: every fifth of a second one goes over, and those that come in between are not lost
/// one after the other.
#[test]
fn quick_clicks_leaf_through_it() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.go(2.6);
    for i in 1..=4 {
        r.click(ON.0, ON.1);
        r.go(0.13);
        assert_eq!(r.turned(), i);
    }
}

/// Moon, sun, moon, sun: twenty times over, as fast as somebody likes. Within half a second it is asleep, or wide awake; from the fifth
/// night on one eye has seen through it.
#[test]
fn it_keeps_up_with_the_sun_and_the_moon() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.go(2.6);
    for _ in 0..4 {
        r.click(ON.0, ON.1);
        r.go(0.35);
    }
    for night in 1..=20 {
        r.until(0.45, "asleep", |r| r.eyes()[0] < -0.3);
        // (It takes a moment before it knows that it is only half asleep.)
        r.go(0.2);
        assert_eq!(r.eyes()[1] > 0.0, night >= 5, "night {night}: {:?}", r.eyes());
        r.click(BACK.0, BACK.1);
        r.until(0.45, "awake", |r| r.eyes()[0] > 0.3);
        r.go(if night == 1 { 0.9 } else { 0.2 });
        r.click(ON.0, ON.1);
        r.step();
    }
    assert_eq!(r.turned(), 4 + 40);
    // It was awake all the time, of course: that it says now and then, not every morning.
    assert!((1..=2).contains(&r.said("read.sun")), "{:?}", r.l.said);
}

/// The corn is of paper. It eats of it all the same; and what is gone is gone, however often they come back to that page.
#[test]
fn it_eats_from_the_corn() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.go(2.6);
    r.click(ON.0, ON.1);
    r.go(0.6);
    r.click(ON.0, ON.1);
    r.until(2.5, "it bites", |r| r.times(Sound::Crunch) == 1);
    r.until(3.0, "it reads what is left", |r| r.said("read.corn") == 1);
}

/// The fish is on its beak and holds on: a page turned at once does not help, one after a moment does. Nobody comes: it lets go by itself.
#[test]
fn the_fish_lets_go_when_a_page_is_turned() {
    let to_the_fish = || {
        let mut r = Reader::new(0).with("read,umbrella,lay");
        r.go(2.6);
        for _ in 0..6 {
            r.click(ON.0, ON.1);
            r.go(0.35);
        }
        r.until(1.0, "it bites", |r| r.times(Sound::SquishIn) == 1);
        r
    };
    let mut r = to_the_fish();
    r.click(ON.0, ON.1);
    let took = r.until(3.0, "it lets go", |r| r.times(Sound::DuangHead) == 1);
    assert!((0.6..1.6).contains(&took), "after {took} s");
    r.until(4.0, "it was the fish", |r| r.said("read.fish") == 1);
    let mut r = to_the_fish();
    let took = r.until(9.0, "it lets go by itself", |r| r.times(Sound::DuangHead) == 1);
    assert!((5.0..7.5).contains(&took), "after {took} s");
}

/// Nobody touches it: it blows, and after forty seconds all of it is over, also for whoever sees it for the first time. The second time
/// it does not wait so long.
#[test]
fn untouched_it_is_over_in_forty_seconds() {
    for (times, most) in [(0, 40.0), (1, 40.0), (2, 32.0), (7, 32.0)] {
        for end in ["hat", "rise", "page"] {
            let mut r = Reader::new(times).with(&format!("read,umbrella+{end}"));
            r.go(1.0);
            let took = r.until(60.0, end, |r| !r.reads());
            assert!(took + 1.0 <= most, "{end}, read {times} times: {took} s");
            assert_eq!((r.said("read.blow"), r.said("read.done")), (1, 0), "{:?}", r.l.said);
            assert!(r.l.said.len() <= 4, "{:?}", r.l.said);
        }
    }
}

/// They begin, and go away: it waits a while, turns the rest by itself, and ends.
#[test]
fn they_have_gone_away_in_the_middle() {
    for pages in 1..=5 {
        let mut r = Reader::new(0).with("read,umbrella");
        r.go(2.6);
        for _ in 0..pages {
            r.click(ON.0, ON.1);
            r.go(1.2);
        }
        r.until(45.0, "it comes to its end", |r| !r.reads());
    }
}

/// What touches the edge of the picture makes that larger, and then it is drawn a second time. So the end asks for its room before
/// anything flies: from the moment it shuts the book the picture changes its size once at most, when it is known how it ends.
#[test]
fn nothing_is_drawn_twice_in_the_end() {
    for end in ["hat", "rise", "page", "owl"] {
        let mut r = Reader::new(0).with(&format!("read,umbrella+{end}"));
        r.go(25.65);
        let mut sizes = vec![];
        for _ in 0..240 {
            r.step();
            let f = r.l.p.frame();
            sizes.push((f.body.w, f.body.h));
        }
        sizes.dedup();
        assert!(sizes.len() <= 2, "{end}: {sizes:?}");
    }
}

/// All that can happen midway, with every ending, and somebody who turns a page whenever they like. Also with the page more that there
/// is for old friends.
#[test]
fn it_comes_to_its_end_whatever_is_in_the_book() {
    for (i, mid) in ["lay", "stuck", "doze"].iter().enumerate() {
        for (k, end) in ["hat", "rise", "page", "owl"].iter().enumerate() {
            let flat = ["umbrella", "smile", "six", "tophat"][(i + k) % 4];
            let mut r = Reader::new([0, 3, 14][i]);
            r.l.p.memory.deeds[find("read").unwrap()].step = [0, 2, 5][i];
            let mut r = r.with(&format!("read,{flat}+{mid}+{end}"));
            r.go(2.6);
            let mut n = 0;
            while r.reads() {
                r.click(ON.0, ON.1);
                r.go([0.4, 1.7, 3.1][(n + k) % 3]);
                n += 1;
                assert!(n < 60, "{mid} {end}: it does not end");
            }
            assert!(r.l.p.memory.deeds[find("read").unwrap()].times == [1, 4, 15][i], "{mid} {end}");
            r.go(1.5);
            r.l.p.play(by_name("idle", "").unwrap(), 0.0);
            r.go(0.5);
            assert!(r.blue() < 0.01, "{mid} {end}: something is left");
        }
    }
}

/// The fish on its head, and then a snack, a hand that lifts it, the door, a curtain: half a second later there is only the duck.
#[test]
fn the_fish_is_gone_at_once() {
    for what in ["fed", "lifted", "sent away", "hidden"] {
        for after in [0.2, 0.9, 2.0, 3.0] {
            let mut r = Reader::new(0).with("read,umbrella+hat");
            r.until(40.0, "the fish has it", |r| r.times(Sound::SquishIn) == 1);
            assert!(r.blue() > 1.2);
            r.go(after);
            match what {
                "fed" => r.l.p.command(id::EAT),
                "sent away" => r.l.p.command(id::QUIT),
                "hidden" => r.l.p.command(id::HIDE),
                _ => {
                    // By its feet: there is no fish before them.
                    let at = r.l.p.feet()[0] - Vec2::Y * 4.0;
                    let on = [Vec2::ZERO, Vec2::new(0.0, -8.0), Vec2::new(8.0, -4.0), Vec2::new(-8.0, -4.0)].into_iter().find(|d| {
                        r.l.p.frame();
                        r.l.p.pointer(Pointer::Down(at + *d)) && r.l.p.pinched()
                    });
                    let at = at + on.expect("its foot");
                    for i in 1..=12 {
                        r.l.p.pointer(Pointer::Move(at - Vec2::new(4.0, 9.0) * i as f32));
                        r.step();
                    }
                }
            }
            r.go(0.5);
            assert!(!r.reads(), "{what} after {after} s");
            let left = r.blue();
            assert!(left < 0.02, "{what} after {after} s: {left} of the fish is left");
            if ["sent away", "hidden"].contains(&what) {
                r.until(0.5, what, |r| r.l.asked.iter().any(|a| matches!(a, Ask::Quit | Ask::Hide)));
            }
        }
    }
}

/// As often as they have read together, so many bites are missing at the corner of its book, of the one it reads by itself, too; and after
/// six of them it has a new one. Nothing else in the picture is another one.
#[test]
fn the_bites_stay() {
    // Its everyday book, half a minute after it has begun with it; and the one they read together, before anybody has turned a page.
    let picture = |name: &str, with: &str, times: u32, secs: f64| {
        let mut r = Reader::new(times);
        r.l.p.play(by_name(name, with).unwrap(), 0.0);
        r.go(secs);
        let f = r.l.p.frame();
        (f.body.w, f.body.px.clone())
    };
    for (name, with, secs, size) in [("big", "book", 3.0, 1.0), ("do", "read,umbrella", 1.9, 1.4)] {
        // (Whoever has read twice is not shown the corner for as long.)
        let all: Vec<_> = (0..=6).map(|n| picture(name, with, n, secs)).collect();
        let mut last = 0;
        for n in 1..6 {
            let (w, was) = &all[0];
            assert_eq!(*w, all[n].0, "{name}");
            let other: Vec<usize> = (0..was.len()).filter(|&i| was[i] != all[n].1[i]).collect();
            let (x, y) = (other.iter().map(|i| i % w), other.iter().map(|i| i / w));
            let wide = x.clone().max().unwrap() - x.min().unwrap();
            let high = y.clone().max().unwrap() - y.min().unwrap();
            assert!(other.len() > last, "{name}: {n} bites are no more than {}", n - 1);
            assert!((wide.max(high) as f32) < 60.0 * size, "{name}, {n} bites: {wide} x {high} pixels have changed");
            last = other.len();
        }
        let new = all[6].1.iter().zip(&all[0].1).filter(|(a, b)| a != b).count();
        assert!(2 * new > 3 * last, "{name}: after six it is another book ({new} pixels, and {last})");
    }
}

/// They press the book it hides behind, or sits under: it stops being silly, and reads.
#[test]
fn whoever_presses_the_book_gets_it_read() {
    for (way, x, y) in [("read.roof", 0.1, 2.15), ("read.out", 0.0, 1.0)] {
        let mut r = Reader::new(0);
        r.l.p.play(by_name("balk", &format!("{way},read")).unwrap(), 0.3);
        r.go(0.9);
        assert_eq!(r.l.p.doing(), BALK);
        r.click(x, y);
        let took = r.until(1.0, way, |r| r.reads());
        assert!(took < 0.3, "{way}: {took} s");
    }
}

/// It wears the ribbon on its forehead, and looks for it everywhere. A hand that takes hold of it has it; and then there is none.
#[test]
fn the_ribbon_comes_off() {
    let k = find("read").unwrap();
    let mut r = Reader::new(1);
    r.l.p.memory.mark = Some((k, r.l.now.unix + 900.0));
    r.until(1.0, "it wears it", |r| r.l.p.wears() == Some(k));
    r.go(1.0);
    r.l.p.frame();
    let at = r.l.p.where_is(Vec3::new(0.10, 1.70, 0.50));
    assert!(r.l.p.pointer(Pointer::Down(at)));
    r.step();
    r.l.p.pointer(Pointer::Up(at));
    // It is not just gone: it sails down past its face, and lies beside its feet for a moment.
    r.go(0.6);
    assert!(r.seen(0.6..1.7, 0.6..2.1, ribbon) > 0.02, "it sails");
    r.go(1.2);
    assert!(r.seen(0.5..1.7, -0.2..0.4, ribbon) > 0.02, "it lies there");
    r.until(1.5, "it has come off", |r| r.l.p.wears().is_none());
    assert!(r.l.p.memory.mark.is_none());
    r.go(5.0);
    assert!(r.l.p.wears().is_none());
}

/// Fingers in its face: the ribbon goes along with the skin, and is not swallowed by that.
#[test]
fn the_ribbon_lies_on_its_skin() {
    // (Drawn up by its face it leans back, and all of its forehead is seen from below.)
    for (what, from, to, most) in [("its left cheek", (-0.50, 1.20), (-1.05, 1.32), 0.85), ("its right cheek", (0.50, 1.20), (1.05, 1.32), 0.85), ("a dent", (-0.24, 1.60), (-0.20, 1.52), 0.85), ("up by its face", (-0.30, 1.35), (-0.30, 2.25), 0.36)] {
        let mut r = Reader::new(1);
        r.l.p.memory.mark = Some((find("read").unwrap(), r.l.now.unix + 900.0));
        r.go(1.5);
        let all = r.seen(-0.7..0.7, 1.3..2.4, ribbon);
        assert!(all > 0.03, "{all}");
        let (a, b) = (r.px(from.0, from.1), r.px(to.0, to.1));
        r.l.p.frame();
        r.l.p.pointer(Pointer::Down(a));
        for i in 1..=60 {
            r.l.p.pointer(Pointer::Move(a.lerp(b, (i as f32 / 20.0).min(1.0))));
            r.step();
            if i % 10 == 0 {
                let left = r.seen(-1.5..1.5, 1.2..3.4, ribbon);
                assert!(left > most * all, "{what}, after {i} pictures: {left} of {all} is to be seen");
            }
        }
    }
}

/// The book stands before its feet. They do not come out through the pages: not when it lies on one and is poked, and not when somebody
/// draws it up by its head, whatever is open.
#[test]
fn its_feet_stay_behind_the_book() {
    let feet = |r: &mut Reader| r.seen(-0.52..0.52, 0.02..0.45, orange);
    for (x, y) in [(0.0, 1.55), (0.45, 1.10), (-0.30, 1.25)] {
        let mut r = Reader::new(0).with("read,umbrella+lay");
        r.leaf_to(5);
        r.go(1.4);
        r.poke(x, y);
        for i in 0..40 {
            r.go(0.05);
            let n = feet(&mut r);
            assert!(n < 0.004, "it lies there and is poked at {x}, {y}: after {i} pictures there are {n} of a foot on the page");
        }
    }
    for page in 0..=6 {
        let mut r = Reader::new(0).with("read,umbrella+doze");
        r.leaf_to(page);
        r.go(0.9);
        let a = r.px(0.0, 1.45);
        r.l.p.frame();
        assert!(r.l.p.pointer(Pointer::Down(a)));
        for i in 1..=28 {
            r.l.p.pointer(Pointer::Move(a - Vec2::Y * 4.0 * i as f32));
            r.step();
            if !r.reads() {
                break;
            }
            let n = feet(&mut r);
            assert!(n < 0.004, "page {page}, drawn up by {} pixels: {n} of a foot on it", 4 * i);
        }
    }
}

/// Somebody pulls at it while the fish has its head: that is drawn long together with it, and its belly does not come out through that.
#[test]
fn its_belly_stays_in_the_fish() {
    // The skin of the fish between its lips and the feet: the lips are paler.
    let skin = |[r, _, b]: [i32; 3]| r < 165 && b > r + 40;
    for to in [(0.02, 1.30), (0.10, 1.50), (0.05, 1.80), (-0.30, 1.20)] {
        let mut r = Reader::new(0).with("read,umbrella+hat");
        r.until(40.0, "it likes it in there", |r| r.said("read.hat") == 1);
        r.go(0.5);
        let (a, b) = (r.px(0.0, 1.0), r.px(to.0, to.1));
        r.l.p.frame();
        assert!(r.l.p.pointer(Pointer::Down(a)));
        for i in 0..36 {
            r.l.p.pointer(Pointer::Move(a.lerp(b, i as f32 / 36.0)));
            r.step();
            let n = r.seen(-0.10..0.10, 0.20..0.60, skin);
            assert!(r.reads() && n > 0.010, "drawn to {to:?}, after {i} pictures: {n} of the fish is before its belly");
        }
    }
}

/// Somebody comes near while it reads for itself, and its beak hangs down behind the book: behind it.
#[test]
fn its_beak_stays_behind_its_own_book() {
    let mut r = Reader::new(4);
    let (far, near) = (r.px(4.0, 1.0), r.px(0.9, 1.0));
    r.l.p.pointer(Pointer::Move(far));
    r.l.p.play((DEEDS[find("read").unwrap()].alone.unwrap())(), 0.3);
    r.l.p.world.quiet = 0.5;
    r.go(4.5);
    r.l.p.pointer(Pointer::Move(near));
    for i in 0..60 {
        r.go(0.05);
        // (Its feet may look out below.)
        let n = r.seen(-0.40..0.40, 0.35..0.68, orange);
        assert!(n < 0.0001, "{i}: {n} of its beak is before the cover");
    }
}

/// The corn has two leaves stuck together: one click, and both of them go, the second one a little later. What sticks out between them
/// it pushes in, and it was not there.
#[test]
fn it_hides_the_corn_between_two_pages() {
    let mut r = Reader::new(0).with("read,umbrella+stuck");
    r.leaf_to(1);
    r.go(0.6);
    let n = r.turned();
    r.click(ON.0, ON.1);
    let took = r.until(1.0, "the second one goes, too", |r| r.turned() == n + 2);
    assert!((0.08..0.40).contains(&took), "after {took} s: nobody sees that there are two");
    r.go(0.45);
    let sticks = r.seen(-1.0..-0.60, 0.0..0.62, corn);
    assert!(sticks > 0.02, "{sticks} of the corn is to be seen between them");
    r.until(1.6, "it has pushed it in", |r| r.seen(-1.0..-0.60, 0.0..0.62, corn) < 0.004);
    r.until(2.0, "it says why", |r| r.said("read.stuck") == 1);
}

/// The ribbon of the book has caught on its tuft, and just then it is wanted elsewhere, or somebody lifts it. It has hung down on one side
/// of its face until now, and does not swing over to the other one; it goes back into the book and is gone with that, and not from one
/// picture to the next.
#[test]
fn a_ribbon_that_is_not_out_yet_goes_with_the_book() {
    for end in ["hat", "page"] {
        let begins = || Reader::new(0).with(&format!("read,umbrella+{end}"));
        // (So long it takes until that is out of the book.)
        let out = begins().until(45.0, "it wears it", |r| r.l.p.wears().is_some());
        // (Whoever lifts it needs a moment for that.)
        for (how, all) in [("sent away", [0.36, 0.20, 0.04]), ("fed", [0.36, 0.20, 0.04]), ("lifted", [0.40, 0.34, 0.28])] {
            for before in all {
                let mut r = begins();
                r.go(out - before);
                // To the left of its beak, to the right of that, and all of it.
                let sides = |r: &mut Reader| [r.seen(-1.4..-0.12, 0.6..2.6, ribbon), r.seen(0.12..1.4, 0.6..2.6, ribbon), r.seen(-1.6..1.6, -0.6..3.4, ribbon)];
                let mut all = vec![sides(&mut r)];
                let at = r.px(0.0, 1.45);
                match how {
                    "sent away" => r.l.p.command(id::HIDE),
                    "fed" => r.l.p.command(id::EAT),
                    _ => {
                        r.l.p.frame();
                        r.l.p.pointer(Pointer::Down(at));
                    }
                }
                for i in 1..=24 {
                    if how == "lifted" {
                        r.l.p.pointer(Pointer::Move(at - Vec2::Y * 7.0 * i as f32));
                    }
                    r.step();
                    all.push(sides(&mut r));
                }
                let text = format!("{end}, {how} {before} s before it is out: {all:.3?}");
                assert!(all.iter().all(|a| a[0] < 0.02), "the other side: {text}");
                assert!(all.windows(2).all(|w| w[0][2] - w[1][2] < 0.08), "all at once: {text}");
                assert!(all[24][2] < 0.01, "it stays: {text}");
            }
        }
    }
}

/// It whistles, its beak in the air, and then it is with the book again: it gets there, and does not jump.
#[test]
fn its_head_does_not_jump() {
    let mut r = Reader::new(0).with("read,umbrella+stuck");
    r.leaf_to(2);
    let mut last = *r.l.p.pose();
    for i in 0..360 {
        r.step();
        let p = *r.l.p.pose();
        let by = (p.head - last.head).abs().max_element().max((p.at - last.at).abs().max_element());
        // (It looks round fast, but within some pictures.)
        assert!(by < 0.25, "after {:.2} s it jumps by {by}", i as f64 * STEP);
        last = p;
    }
}

/// What has jumped comes down, also when somebody pokes it in the middle of that: when it jumps on the book, when that knocks under it, and
/// when the fish throws it up.
#[test]
fn it_does_not_hang_in_the_air() {
    for (end, most) in [("hat", 0.55), ("owl", 0.45)] {
        for k in 0..22 {
            let mut r = Reader::new(0).with(&format!("read,umbrella+{end}"));
            r.until(40.0, "it has had its bite", |r| r.times(Sound::Crunch) > 0);
            r.go(0.5 + 0.16 * k as f64);
            r.poke(0.0, 1.35);
            let (mut longest, mut now) = (0.0f64, 0.0);
            for _ in 0..90 {
                r.step();
                now = if r.l.p.pose().at.y > 0.27 { now + STEP } else { 0.0 };
                longest = longest.max(now);
            }
            assert!(longest < most, "{end}, poked {:.2} s after the bite: it hangs there for {longest} s", 0.5 + 0.16 * k as f64);
        }
    }
}

/// It draws breath, and somebody just touches the book for one picture. It goes on waiting for them, but not for ever.
#[test]
fn a_touch_while_it_blows_does_not_stop_it_for_good() {
    for breath in [1, 2, 3] {
        let mut r = Reader::new(0).with("read,umbrella+hat");
        r.until(30.0, "it blows", |r| r.times(Sound::Sniff) == breath);
        let at = r.px(ON.0, ON.1);
        r.l.p.pointer(Pointer::Down(at));
        r.l.p.pointer(Pointer::Lost);
        r.step();
        let start = r.l.now.unix;
        r.until(60.0, "it comes to its end", |r| !r.reads());
        assert!(r.l.now.unix - start < 34.0, "breath {breath}: {} s more", r.l.now.unix - start);
    }
}

/// Pages nobody can turn any more: once the fish has let go, and when the wind has turned all of them. A press on the book is answered
/// there as well: it shuts it.
#[test]
fn whoever_presses_a_book_that_is_read_shuts_it() {
    let mut fish = Reader::new(0).with("read,umbrella+hat");
    fish.leaf_to(6);
    fish.go(1.8);
    fish.click(ON.0, ON.1);
    fish.until(3.0, "the fish lets go", |r| r.times(Sound::DuangHead) == 1);
    let mut wind = Reader::new(0).with("read,umbrella+hat");
    wind.until(40.0, "the wind is over", |r| r.said("read.blow") == 1);
    for (what, mut r) in [("the fish", fish), ("the wind", wind)] {
        r.go(0.5);
        let n = r.heard.len();
        r.click(ON.0, ON.1);
        assert!(r.heard[n..].iter().any(|c| c.sound == Sound::Tick), "after {what} a press is not heard");
        let took = r.until(3.0, "it shuts it", |r| r.times(Sound::Thud) > if what == "the wind" { 2 } else { 1 });
        assert!(took < 0.8, "after {what} it takes {took} s");
    }
}

/// They cannot wait: they press the book while it is still shut. It opens it at once, and is startled. And from the picture on in which
/// it is open, a click turns a page.
#[test]
fn a_press_on_the_shut_book_opens_it() {
    let opens = |after: Option<f64>| {
        let mut r = Reader::new(0).with("read,umbrella");
        if let Some(t) = after {
            r.go(t);
            r.click(0.1, 0.35);
        }
        r.until(5.0, "it is open", |r| r.open());
        let open = r.l.now.unix;
        r.click(ON.0, ON.1);
        r.until(0.5, "the first page goes", |r| r.turned() == 1);
        open
    };
    let usual = opens(None);
    for t in [0.75, 0.95, 1.15] {
        let took = opens(Some(t));
        assert!(took < usual - 0.05, "pressed after {t} s it is open {} s later than when nobody does that", took - usual);
    }
}

/// The screen becomes another one in the middle of it, or they turn their phone: all of it moves to where it is to be seen.
#[test]
fn it_moves_when_the_screen_gets_narrow() {
    let mut r = Reader::new(0);
    r.l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 740.0, h: 390.0, scale: 1.0 }];
    (r.l.p.spot, r.l.p.home) = (Vec2::new(620.0, 340.0), Vec2::new(620.0, 340.0));
    r.go(1.0);
    let mut r = r.with("read,umbrella");
    r.leaf_to(3);
    r.l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 390.0, h: 740.0, scale: 1.0 }];
    r.l.p.stays_in();
    r.go(1.2);
    for page in 3..=6 {
        r.go(0.8);
        let f = r.l.p.frame();
        let x = |i: usize| f.x as f32 + (i % f.body.w) as f32;
        let off = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 128).map(|(i, _)| (-x(i)).max(x(i) + 1.0 - 390.0)).fold(f32::MIN, f32::max);
        assert!(off <= 12.0, "page {page}: {off} pixels are off the screen");
        r.click(ON.0, ON.1);
    }
}

/// Whatever is heard is heard once: also when it is poked just then, again and again, and has to stop for that. And a leaf that its
/// breath has lifted claps down once.
#[test]
fn no_sound_is_heard_over_and_over() {
    for every in [0.0, 0.7, 1.3, 2.9] {
        let mut r = Reader::new(0).with("read,umbrella+stuck+hat");
        let (mut last, mut n): (Vec<(f64, Cue)>, _) = (vec![], 0);
        let mut poked = 0.0;
        while r.reads() && r.l.now.unix < at(0, 15, 2).unix {
            r.step();
            // (Fingers that hold its skin while it moves draw that out: it creaks, notch after notch.)
            for c in r.heard.drain(..).filter(|c| c.sound != Sound::Stretch) {
                // (Its skin answers fingers as often as those press.)
                let again = last.iter().filter(|(t, o)| r.l.now.unix - t < 0.25 && o.sound == c.sound && o.pitch == c.pitch && o.gain == c.gain).count();
                assert!(again < 2, "poked every {every} s, after {:.2} s: {:?} is heard for the third time in a quarter of a second", r.l.now.unix - at(0, 15, 0).unix, c.sound);
                last.push((r.l.now.unix, c));
            }
            poked += STEP;
            if every > 0.0 && poked > every {
                poked = 0.0;
                r.poke(if n % 2 > 0 { 0.3 } else { -0.3 }, 1.4);
                n += 1;
            }
        }
    }
}

/// One flick of the wheel has many notches, and a touchpad runs out for a second: that is one page. The next flick is the next one.
#[test]
fn a_flick_of_the_wheel_is_one_page() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.until(3.0, "the book is open", |r| r.open());
    r.go(0.5);
    for i in 1..=3 {
        // Six notches, one after the other.
        for _ in 0..6 {
            r.wheel(0.3, 0.3, -1.0);
            r.go(0.034);
        }
        r.go(0.6);
        assert_eq!(r.turned(), i, "a flick of a wheel");
    }
    for i in 1..=2 {
        for k in 0..60 {
            r.wheel(0.3, 0.3, 0.30 * 0.93f32.powi(k));
            r.step();
        }
        r.go(0.6);
        assert_eq!(r.turned(), 3 + i, "a flick on a touchpad");
    }
}

/// A double click is two clicks: the second page goes as soon as the first one has set out.
#[test]
fn a_double_click_turns_two() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.until(3.0, "the book is open", |r| r.open());
    r.go(0.5);
    let at = r.px(ON.0, ON.1);
    for _ in 0..2 {
        r.l.p.pointer(Pointer::Down(at));
        r.go(0.034);
        r.l.p.pointer(Pointer::Up(at));
        r.go(0.034);
    }
    r.go(0.4);
    assert_eq!(r.turned(), 2);
}

/// Whoever leaves in the middle has read so much with it all the same: it is glad of that.
#[test]
fn half_a_book_is_worth_something() {
    let mut r = Reader::new(0).with("read,umbrella");
    r.leaf_to(3);
    r.go(0.5);
    let before = r.l.p.mood.level;
    let at = r.l.p.cross().unwrap();
    r.l.p.pointer(Pointer::Down(at));
    r.l.p.pointer(Pointer::Up(at));
    r.until(1.5, "it is over", |r| !r.reads());
    r.go(0.5);
    assert!(r.l.p.mood.level > 62.0, "its mood was {before}, and is {}", r.l.p.mood.level);
}

/// It reads for itself. Somebody comes near: it has been asleep all the time, deeply. They go, and it reads on.
#[test]
fn caught_reading_it_is_asleep() {
    let mut r = Reader::new(3);
    let far = r.px(4.0, 1.0);
    r.l.p.pointer(Pointer::Move(far));
    r.l.p.play((DEEDS[find("read").unwrap()].alone.unwrap())(), 0.3);
    r.l.p.world.quiet = 0.5;
    r.go(4.0);
    r.until(0.5, "it reads", |r| r.eyes()[0] > 0.0);
    let near = r.px(0.8, 1.3);
    r.l.p.pointer(Pointer::Move(near));
    r.until(0.5, "asleep", |r| r.eyes()[1] < -0.3);
    r.l.p.pointer(Pointer::Move(far));
    r.until(1.2, "awake", |r| r.eyes()[0] > 0.0);
    assert!(r.heard.is_empty() && r.l.said.is_empty(), "{:?}", r.l.said);
}

/// On a telephone the page has a button for its menu, just beside its head on the right. The cross is not on top of that, and on the screen.
#[test]
fn the_cross_leaves_the_button_of_the_page_alone() {
    for (w, h, unit, x) in [(360.0, 640.0, 80.0, 238.0), (360.0, 800.0, 120.0, 199.0), (390.0, 844.0, 130.0, 216.0), (740.0, 390.0, 80.0, 420.0), (820.0, 1180.0, 120.0, 400.0)] {
        let mut r = Reader::new(0);
        r.l.p.means = Means::Touch;
        r.l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale: unit / 100.0 }];
        (r.l.p.spot, r.l.p.home) = (Vec2::new(x, h - 60.0), Vec2::new(x, h - 60.0));
        r.go(1.0);
        let mut r = r.with("read,smile");
        r.go(3.0);
        let (at, feet, round) = (r.l.p.cross().unwrap(), r.l.p.spot.x, 0.17 * unit);
        let button = (feet + 0.62 * unit).clamp(8.0, w - 52.0);
        assert!(at.x + round < button - 1.0 || at.x - round > button + 44.0 + 1.0, "{w} x {h}: the cross is at {}, the button at {button}", at.x);
        assert!(at.x > round && at.x < w - round, "{w} x {h}: the cross is at {}", at.x);
    }
}

/// The letters of sleep rise over its head: they do not drift across the cross beside it, and nothing else flies there either.
#[test]
fn nothing_flies_over_its_cross() {
    for (mid, end) in [("doze", "hat"), ("stuck", "owl"), ("doze", "page")] {
        let mut r = Reader::new(3).with(&format!("read,{mid}+{end}"));
        r.go(2.6);
        let (mut n, mut asleep) = (0, 0);
        while r.reads() {
            if n % 34 == 0 {
                r.click(ON.0, ON.1);
                // (Their pointer has gone, and the cross with it.)
                r.l.p.pointer(Pointer::Move(Vec2::ZERO));
                r.go(0.5);
            }
            r.go(0.1);
            n += 1;
            let (shut, u) = (r.eyes()[1] < 0.3, r.l.p.unit());
            let Some(cross) = r.l.p.cross() else { continue };
            let crown = r.px(0.45, 2.1);
            let f = r.l.p.frame();
            let near = |q: Vec2, far: f32| {
                let at = |i: usize| Vec2::new((f.x as usize + i % f.air.w) as f32, (f.y as usize + i / f.air.w) as f32);
                f.air.px.iter().enumerate().any(|(i, p)| p[3] > 8 && at(i).distance(q) < far * u)
            };
            asleep += (shut && near(crown, 0.35)) as u32;
            assert!(!near(cross, 0.16), "{mid} {end}, {n} pictures: something is where its cross will be, and it has said {:?}", r.l.said.last());
        }
        assert!(asleep > 8, "{mid} {end}: nothing rises over its head while it sleeps ({asleep} pictures)");
    }
}

/// On a telephone all of it is on the screen, the fish and what comes out of the book, too.
#[test]
fn it_fits_on_a_telephone() {
    for (w, h, scale) in [(360.0, 640.0, 1.0), (390.0, 740.0, 1.2)] {
        for (end, side) in [("hat", 0.5), ("rise", 0.2), ("page", 0.5), ("owl", 0.8)] {
            let mut r = Reader::new(0);
            r.l.p.means = Means::Touch;
            r.l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
            (r.l.p.spot, r.l.p.home) = (Vec2::new(w * side, h - 60.0), Vec2::new(w * side, h - 60.0));
            r.go(1.0);
            let mut r = r.with(&format!("read,smile+{end}"));
            let (mut worst, mut n) = ((0.0f32, 0.0), 0);
            while r.reads() {
                if n % 24 == 0 && n > 40 {
                    r.click(ON.0, ON.1);
                }
                for _ in 0..6 {
                    r.step();
                }
                n += 1;
                // (It has to get there first.)
                if n < 12 || n % 2 > 0 {
                    continue;
                }
                let f = r.l.p.frame();
                let x = |i: usize| f.x as f32 + (i % f.body.w) as f32;
                let off = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 128).map(|(i, _)| (-x(i)).max(x(i) + 1.0 - w)).fold(f32::MIN, f32::max);
                if off > worst.0 {
                    worst = (off, n as f32 * 0.1);
                }
            }
            assert!(worst.0 <= 0.03 * w, "{end} on {w}: {} pixels are off the screen after {} s", worst.0, worst.1);
        }
    }
}
