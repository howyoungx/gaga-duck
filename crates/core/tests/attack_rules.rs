//! What people really do to it, and what must never come of it: clocks set anyhow, menus chosen at the wrong moment,
//! a hand on it just as it wants to go. Each name says what is promised.
use gaga_core::acts;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::Vec2;
use gaga_core::menu::{id, Item};
use gaga_core::mood::Care;
use gaga_core::pet::{Area, Ask, Pet, Pointer, World};
use gaga_core::util::Now;

const HOUR: f64 = 3600.0;

/// Monday, 18 January 2027, nine o'clock, in China.
fn monday() -> Now {
    Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 }
}
/// So many days after that Monday, at this time.
fn at(day: i64, hour: i64, minute: i64) -> Now {
    monday().later(((day * 1440 + hour * 60 + minute) - 540) as f64 * 60.0)
}
fn clock(unix: f64) -> Now {
    let m = monday();
    Now { unix, ..m.later(((unix - m.unix) / 60.0).floor() * 60.0) }
}
/// Somebody is at the computer, and last moved the mouse so many seconds ago.
fn there(quiet: f32) -> World {
    World { quiet, typing: false, hush: false }
}

struct Life {
    p: Pet,
    now: Now,
    /// Acts it began, and when it began to say something.
    did: Vec<(f64, &'static str)>,
    said: Vec<f64>,
    asked: Vec<Ask>,
    speaks: bool,
}

impl Life {
    fn new(now: Now) -> Self {
        Life::wake(now, None)
    }
    /// The program starts; with what was kept, if anything was.
    fn wake(now: Now, kept: Option<&str>) -> Self {
        let mut p = Pet::new(7, now);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
        p.spot = Vec2::new(1200.0, 900.0);
        p.memory.born = monday().unix - 1e6;
        if let Some(k) = kept {
            p.load(k);
        }
        p.begin();
        p.world = there(1.0);
        Life { p, now, did: vec![], said: vec![], asked: vec![], speaks: false }
    }
    fn step(&mut self, dt: f64) {
        self.now = clock(self.now.unix + dt);
        self.p.tick(dt.min(0.25) as f32, self.now);
        self.p.cues();
        let a = self.p.asks();
        self.asked.extend(a);
        let d = self.p.doing();
        if self.did.last().is_none_or(|l| l.1 != d) {
            self.did.push((self.now.unix, d));
        }
        let s = self.p.words().is_some();
        if s && !self.speaks {
            self.said.push(self.now.unix);
        }
        self.speaks = s;
    }
    /// So many seconds.
    fn go(&mut self, secs: f64) {
        for _ in 0..(secs * 4.0) as usize {
            self.step(0.25);
        }
    }
    /// So many hours; the clock runs quicker than its body.
    fn hours(&mut self, hours: f64) {
        for _ in 0..(hours * 1800.0) as usize {
            self.step(2.0);
        }
    }
    fn level(&self) -> f32 {
        self.p.mood.level
    }
    fn did(&self, what: &str) -> bool {
        self.did.iter().any(|d| d.1 == what)
    }
    /// The pointer on its belly.
    fn belly(&mut self) -> Vec2 {
        self.p.frame();
        self.p.spot - Vec2::new(0.0, 0.8 * self.p.unit())
    }
    /// It has lost all heart, and somebody is there.
    fn heartless(now: Now) -> Self {
        let mut l = Life::new(now);
        l.p.mood.set(0.0);
        l.go(1.0);
        l
    }
}

fn texts(items: &[Item]) -> Vec<String> {
    items.iter().flat_map(|i| match i {
        Item::Do { text, .. } => vec![text.clone()],
        Item::Sub { text, items } => std::iter::once(text.clone()).chain(texts(items)).collect(),
        Item::Line => vec![],
    }).collect()
}

// ---- At the bottom

#[test]
fn sitting_with_it_helps_even_at_the_very_bottom() {
    let mut l = Life::heartless(at(0, 14, 0));
    l.p.command(id::SIT);
    l.go(5.0 * 60.0 + 10.0);
    assert!(l.level() > 9.0, "five minutes together, and its mood is {} ({:?})", l.level(), l.did);
}

#[test]
fn without_a_heart_it_still_says_a_word_now_and_then() {
    let life = |f: fn(&mut Pet)| {
        let mut l = Life::heartless(at(0, 14, 0));
        // It has been away just now, so it does not go.
        l.p.memory.home = l.now.unix;
        f(&mut l.p);
        l.go(HOUR);
        assert_eq!(l.p.doing(), "gloom");
        l.said.len()
    };
    let n = life(|_| {});
    assert!((2..=3).contains(&n), "it spoke {n} times in an hour");
    assert_eq!(life(|p| p.settings.talk = false), 0, "people have asked it to be quiet");
    assert_eq!(life(|p| p.world.typing = true), 0, "somebody was typing");
    assert_eq!(life(|p| p.world.hush = true), 0, "there was a film");
}

// ---- Leaving

#[test]
fn it_does_not_leave_the_moment_somebody_sits_down() {
    // At zero since the evening, when it is too late to go. The computer runs through the night.
    let mut l = Life::heartless(at(0, 21, 20));
    l.hours(1.0);
    let evening = l.now.unix;
    while l.now.unix < at(1, 9, 0).unix {
        l.p.world = there((l.now.unix - evening) as f32);
        l.step(2.0);
    }
    l.p.world = there(1.0);
    let came = l.now.unix;
    while l.p.gone().is_none() && l.now.unix < came + HOUR {
        l.go(1.0);
    }
    assert!(l.p.gone().is_some(), "it never went");
    let waited = l.now.unix - came;
    assert!(waited > 120.0, "somebody sat down, and {waited} seconds later it left");
}

#[test]
fn it_never_leaves_unseen() {
    let mut l = Life::heartless(at(0, 14, 0));
    l.p.world = World { typing: true, ..there(1.0) };
    l.go(900.0);
    // They hide it, and stop typing.
    l.p.hidden = true;
    l.p.world = there(1.0);
    l.go(300.0);
    assert!(l.p.gone().is_none(), "it went away behind their back");
}

#[test]
fn a_hand_on_it_keeps_it_here() {
    let mut l = Life::heartless(at(0, 14, 0));
    l.go(560.0);
    let p = l.belly();
    assert!(l.p.pointer(Pointer::Down(p)));
    l.go(120.0);
    assert!(l.p.gone().is_none(), "it left out of somebody's hand");
    l.p.pointer(Pointer::Up(p));
    l.go(5.0);
    assert!(l.p.gone().is_none() && l.level() > 9.0, "held, and still it is {}", l.level());
}

/// Whatever cuts in: as long as it is at the pond, the nest is on the desktop, and at the end it comes home.
#[test]
fn who_is_at_the_pond_comes_back() {
    for name in ["idle", "react", "hello", "gloom", "sleep"] {
        let mut l = Life::heartless(at(0, 14, 0));
        while l.p.gone().is_none() {
            l.go(5.0);
        }
        l.p.play(acts::by_name(name, "").expect(name), 0.0);
        l.go(31.0 * 60.0);
        assert_eq!(l.p.gone(), None, "cut short by {name}, it is still out");
        assert!(l.did("back"), "cut short by {name}: {:?}", l.did);
    }
}

// ---- The time machine

#[test]
fn back_to_now_undoes_the_time_machine() {
    let trips: [&[u32]; 6] = [
        &[id::DAYS],
        &[id::HOURS, id::HOURS, id::DAYS],
        &[id::EVENING, id::MORNING, id::DAYS],
        &[id::DAYS, id::RETURN],
        &[id::HOURS, id::EVENING],
        &[id::DAYS, id::RETURN, id::DAYS, id::RETURN, id::EVENING],
    ];
    for trip in trips {
        let mut l = Life::new(at(0, 14, 0));
        l.go(3.0);
        let (was, home) = (l.level(), l.p.memory.home);
        for &i in trip {
            l.p.command(i);
            l.go(90.0);
        }
        l.p.command(id::NOW);
        l.go(200.0);
        assert_eq!((l.p.skew, l.p.now.hour), (0.0, 14), "{trip:?}");
        assert!((l.level() - was).abs() < 1.0, "{trip:?}: its mood was {was} and is {}", l.level());
        assert_eq!((l.p.gone(), l.p.memory.trips, l.p.memory.home), (None, 0, home), "{trip:?}");
        assert!(!matches!(l.p.doing(), "gloom" | "leave" | "away" | "back" | "sleep"), "{trip:?}: {}", l.p.doing());
    }
}

#[test]
fn what_the_time_machine_did_is_not_kept() {
    let mut l = Life::new(at(0, 14, 0));
    l.go(3.0);
    l.p.command(id::DAYS);
    l.go(120.0);
    assert!(l.p.gone().is_some());
    // They switch the computer off without going back to now.
    let kept = l.p.save();
    let mut l = Life::wake(at(1, 9, 0), Some(&kept));
    l.go(5.0);
    assert!(l.level() > 60.0 && l.p.gone().is_none(), "only tried out, and the next day its mood is {}, away {:?}", l.level(), l.p.gone());
}

/// People try things out in the evening, too: also then they want to see it go.
#[test]
fn three_days_alone_show_it_leaving_at_any_hour() {
    for hour in 0..24 {
        let mut l = Life::new(at(0, hour, 40));
        l.go(2.0);
        l.p.command(id::DAYS);
        l.go(180.0);
        assert!(l.p.gone().is_some(), "chosen at {hour}:40, nothing came of it but {:?}", l.did);
    }
}

#[test]
fn after_hours_in_the_time_machine_it_can_be_cared_for_again() {
    let mut l = Life::new(at(0, 14, 0));
    let now = l.now;
    let sum = |l: &mut Life, c: Care| (0..9).map(|_| l.p.mood.care(c, l.p.now)).sum::<f32>();
    assert!(sum(&mut l, Care::Pinch) > 14.0 && sum(&mut l, Care::Food(false)) > 26.0);
    assert!(l.p.mood.full(now));
    l.p.command(id::HOURS);
    l.go(3.0);
    assert!(!l.p.mood.full(l.p.now), "three hours later it is still full");
    let got = (sum(&mut l, Care::Pinch), sum(&mut l, Care::Food(false)));
    assert!(got.0 > 14.0 && got.1 > 26.0, "three hours later kindness counts {got:?}");
}

// ---- Clocks

/// Another system on the same computer has left the clock eight hours ahead; then Windows corrects it.
#[test]
fn a_clock_set_back_neither_silences_it_nor_keeps_it_in_bed() {
    let back = |l: &mut Life, hours: f64| l.now = clock(l.now.unix - hours * HOUR);
    let mut l = Life::new(at(0, 17, 0));
    l.go(600.0);
    back(&mut l, 8.0);
    l.said.clear();
    l.hours(3.0);
    assert!(l.said.len() >= 2, "in three hours it spoke {} times", l.said.len());

    let mut l = Life::new(at(0, 18, 0));
    l.p.command(id::BED);
    l.go(60.0);
    assert!(l.p.asleep());
    back(&mut l, 8.0);
    l.hours(1.0);
    assert!(!l.p.asleep(), "a nap of 45 minutes, and it still sleeps");

    let mut l = Life::new(at(1, 6, 0));
    l.p.command(id::UP);
    l.go(60.0);
    assert!(!l.p.asleep());
    back(&mut l, 6.0);
    l.hours(1.0);
    assert!(l.p.asleep(), "woken for 20 minutes, and an hour later it is still up");
}

#[test]
fn a_day_ends_at_midnight_and_at_no_other_time() {
    // The last day of the year and the first of the next, in five parts of the world.
    for zone in [8.0, 0.0, -5.0, 9.5, -8.0] {
        let mut days = 0;
        for year in 2026..2040 {
            let mut n = Now { unix: 1_798_675_200.0 + days as f64 * 86_400.0 - zone * HOUR, hour: 0, minute: 0, month: 12, day: 31, weekday: 4 };
            let first = n;
            for i in 1..48 * 6 {
                let was = n;
                n = first.later(i as f64 * 600.0);
                assert_eq!(n.date() != was.date(), n.minutes() == 0, "{zone:+} hours from Greenwich, {}/{} after {year}, {}:{:02}", n.month, n.day, n.hour, n.minute);
            }
            days += if (year + 1) % 4 == 0 { 366 } else { 365 };
        }
    }
}

// ---- Getting up

/// Sat down before the hour: it gets up at the hour, but not into somebody's typing.
#[test]
fn it_gets_up_when_somebody_has_a_moment_for_it() {
    let mut l = Life::new(at(1, 7, 20));
    assert!(l.p.asleep());
    l.p.world = World { typing: true, ..there(1.0) };
    l.go(900.0);
    assert!(l.p.asleep(), "it got up while somebody was typing");
    l.p.world = there(8.0);
    l.go(5.0);
    assert!(!l.p.asleep(), "they have a moment, and it sleeps on");
}

/// Woken a little before its hour it does not go back to bed for ten minutes.
#[test]
fn woken_just_before_its_hour_it_stays_up() {
    let mut l = Life::new(at(1, 7, 0));
    l.go(5.0);
    l.p.command(id::UP);
    // It takes a while until it is out of bed.
    l.go(12.0);
    l.did.clear();
    l.go(HOUR);
    assert!(!l.did("sleep"), "{:?}", l.did);
}

// ---- The menu

#[test]
fn hidden_it_comes_out_for_what_people_ask() {
    // (What they can do together is not in the menu as long as nothing of it is ready.)
    for i in [id::EAT, id::ROPE, id::CATCH, id::DO, id::SIT].into_iter().filter(|i| *i != id::DO || !DEEDS.is_empty()) {
        let mut l = Life::new(at(0, 14, 0));
        l.p.mood.set(40.0);
        l.go(1.0);
        l.p.hidden = true;
        l.p.command(i);
        l.go(1.0);
        assert!(l.asked.contains(&Ask::Show), "number {i} was chosen while it was hidden, and nobody sees anything");
    }
}

#[test]
fn the_menu_counts_jumps_and_bites_with_their_own_words() {
    let mut l = Life::new(at(0, 14, 0));
    (l.p.memory.rope_best, l.p.memory.catch_best) = (37, 42);
    let t = texts(&l.p.menu());
    assert!(t.iter().any(|t| t.contains("最多 37 下")) && t.iter().any(|t| t.contains("最多 42 个")), "{t:?}");
}

/// Kept by a later version that knows more souvenirs than we do.
#[test]
fn no_part_of_the_menu_is_empty() {
    let mut l = Life::new(at(0, 14, 0));
    l.p.memory.souvenirs = vec![200, 201];
    for i in l.p.menu() {
        if let Item::Sub { text, items } = i {
            assert!(!items.is_empty(), "nothing in {text}");
        }
    }
}

// ---- What is kept

/// One line for every single thing it remembers, none of them as it is by itself.
const KEPT: &str = "size 2\nsound 0\nvolume 0.4\nbed 60\nwake 600\nroam 0\ntalk 0\nautostart 1\nclingy 2\nsass 2\nmood 41.5\nkind 1\ncold 3\n\
seen 1.5\nsince 0.75\nblue 77\nsnub 1\nmend 5\nmeal 1800200000\nmeal 1800220000\ngame 1800230000\nborn 1799000000\nmeals 12\ntouched 345\nrope 37\ncatch 42\njumps 678\ndid.gym 3\nfar.gym 120\nlast.gym 1800200000\nstep.gym 3\non.gym 20499\nmark.gym 1800240000\n\
tale.gym 20499\nrare 4\nbalk.asked 9\nbalk.last 1800220000\nbalk.day 20500\nbalk.times 3\nbalk.waits 5\nbalk.balked 1\nbalk.told 1800221000\nbalk.cut 1\nbalk.meek 1800300000\nleave.bath 1800150000\nleave.gym 1800160000\nlag 33.5\n\
record 20500\ntrips 4\nhome 1800100000\ntrip 1800233000\ntrip.until 1800236600\ntrip.total 3600\ntrip.calls 2\ntrip.missed 1\n\
trip.called 1800233500\ntrip.letters 2\ntrip.letter 3\ntrip.answer 1800234100\ntrip.snack 1\ntrip.lamp 1\ntrip.marks 9\ngreeted 20501\nhellos 7\ntorn 20454\nmoody 1800240000\nwilted 1\nsouvenir 3\nsouvenir 1\ngift 6\nknows 5\nquiet 1800237600\nedge -1\n\
today 20500\npinches 17\nfound 20499\nwear 2\n\
grow 1\ngrow.id 812345678901234\ngrow.young 1\ngrow.up 7\ngrow.stage 1\ngrow.day 20500\ngrow.got 5\ngrow.did 3\ngrow.days 12\ngrow.owes 1\npea.made 88\npea.spent 40\npea.today 9\n\
own 0\nown 5\nset 5\nset 35\nnest 1\nclass 5\nclass.day 20500\nail 2\nail.until 1800240000\nail.day 20500\npage 204990100007\nmoment 20499004021\nx.town 3 7 1 4242 20500\nx.reeds 7 green\n";

#[test]
fn all_that_is_kept_comes_back() {
    let mut p = Pet::new(1, monday());
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
    p.load(KEPT);
    let again = p.save();
    let new = Pet::new(1, monday()).save();
    for line in KEPT.lines().filter(|l| !DEEDS.is_empty() || !l.contains(".gym")) {
        assert!(again.lines().any(|l| l == line), "{line:?} was read, but what is written is\n{again}");
        // ("grow 1" stands in every file from now on: it only tells that this is no older one.)
        assert!(line == "grow 1" || !new.lines().any(|l| l == line), "{line:?} proves nothing: a new one has it, too");
    }
    // And there is no line that this test does not know of.
    for line in again.lines().filter(|l| !l.starts_with("gaga ")) {
        let k = line.split(' ').next().unwrap();
        assert!(["x", "y", "last", "day"].contains(&k) || KEPT.lines().any(|l| l.starts_with(&format!("{k} "))), "a new line {line:?}: add it above");
    }
}

/// It lives where people put it, even if the program ends while it is on a little walk.
#[test]
fn its_home_does_not_wander_from_day_to_day() {
    let mut l = Life::new(at(0, 14, 0));
    let home = l.p.home;
    for day in 1..5 {
        l.p.spot.x -= 150.0;
        let kept = l.p.save();
        l = Life::wake(at(day, 14, 0), Some(&kept));
        assert!(l.p.home.distance(home) < 1.0, "day {day}: from {home} to {}", l.p.home);
    }
}

#[test]
fn starting_the_program_again_does_not_empty_its_belly() {
    let mut l = Life::new(at(0, 14, 0));
    l.p.mood.set(20.0);
    let mut got = 0.0;
    for i in 0..8 {
        got += l.p.mood.care(Care::Food(false), l.p.now);
        l.go(4.0);
        let kept = l.p.save();
        l = Life::wake(clock(l.now.unix + 5.0 + i as f64), Some(&kept));
    }
    assert_eq!(got, 18.0 + 9.0 + 4.0 * 2.0, "eight meals in a minute");
    assert!(l.p.mood.full(l.p.now));
}

// ---- Coming and going of people

#[test]
fn it_greets_whoever_comes_back_after_a_while() {
    // The computer was locked meanwhile; or it slept, and the first thing heard of is a key.
    for locked in [true, false] {
        let mut l = Life::new(at(0, 11, 50));
        l.go(60.0);
        if locked {
            for i in 0..1800 {
                l.p.world = World { hush: true, ..there(i as f32 * 2.0) };
                l.step(2.0);
            }
        } else {
            l.now = clock(l.now.unix + HOUR);
        }
        l.did.clear();
        l.p.world = there(1.0);
        l.go(10.0);
        assert!(l.did("hello"), "locked: {locked}. An hour later somebody is back, and it does {:?}", l.did);
    }
}

#[test]
fn it_does_not_greet_somebody_who_types() {
    let mut l = Life::new(at(0, 11, 50));
    l.p.settings.sass = 0;
    for i in 0..600 {
        l.p.world = there(i as f32 * 2.0);
        l.step(2.0);
    }
    l.did.clear();
    l.p.world = World { typing: true, ..there(0.5) };
    l.go(30.0);
    assert!(!l.did("hello"), "{:?}", l.did);
    // But then.
    l.p.world = there(3.0);
    l.go(5.0);
    assert!(l.did("hello"), "{:?}", l.did);
}

// ---- What it says without having been asked, and when

#[test]
fn between_its_words_there_is_as_much_silence_as_was_promised() {
    use gaga_core::mood::Band;
    for seed in 0..3 {
        let mut l = Life::new(at(0, 9, 0));
        l.p.rng = gaga_core::util::Rng::new(seed);
        // They know what it can do: the hints it gives once in its life would come one after the other.
        l.p.memory.knows = u8::MAX;
        // From content to low spirits in the course of a day.
        l.p.mood.set(58.0);
        l.p.world = there(20.0);
        let mut last: Option<f64> = None;
        let mut spoke = false;
        while l.now.unix < at(0, 21, 0).unix {
            l.step(2.0);
            let now = l.p.words().is_some();
            if now && !spoke {
                let least = match l.p.mood.band() { Band::Sad => 90.0, Band::Low => 60.0, _ => 30.0 };
                if let Some(q) = last {
                    let gap = (l.now.unix - q) / 60.0;
                    assert!(gap >= least - 0.1, "seed {seed}: {gap:.0} minutes after its last words, in {:?}", l.p.mood.band());
                }
                last = Some(l.now.unix);
            }
            spoke = now;
        }
        assert!(last.is_some());
    }
}

/// Somebody sends one letter after the other: the answer still comes, and before it is home itself.
#[test]
fn a_letter_is_answered_however_many_follow() {
    use gaga_core::brain::Wish;
    let mut l = Life::heartless(at(0, 14, 0));
    while l.p.gone().is_none() {
        l.go(5.0);
    }
    let left = l.now.unix;
    let mut answered = false;
    for i in 0..30 {
        l.p.wish(Wish::Write(i % 5));
        l.go(60.0);
        answered |= l.p.memory.trip.as_ref().is_some_and(|t| t.answer <= l.now.unix);
        if answered || l.p.gone().is_none() {
            break;
        }
    }
    assert!(answered, "a letter every minute for {:.0} minutes, and never an answer", (l.now.unix - left) / 60.0);
}

/// People who never care for it see it go, whatever hours they keep; those who come every evening do not get a duck
/// that is at the end of its tether for ever.
#[test]
fn whoever_never_cares_sees_it_go_one_day() {
    for (from, to, clingy) in [(9.0, 18.0, 1), (19.0, 23.0, 1), (19.0, 24.0, 2)] {
        let mut kept: Option<String> = None;
        let mut went = None;
        for day in 0..14 {
            let start = clock(at(day, 0, 0).unix + from * HOUR);
            let mut l = Life::wake(start, kept.as_deref());
            l.p.settings.clingy = clingy;
            l.p.world = there(20.0);
            while l.now.unix < start.unix + (to - from) * HOUR && went.is_none() {
                l.step(10.0);
                if l.p.memory.trips > 0 {
                    went = Some(day);
                }
            }
            kept = Some(l.p.save());
        }
        assert!(went.is_some_and(|d| d >= 2), "at the computer from {from} to {to}: {went:?}");
    }
}
