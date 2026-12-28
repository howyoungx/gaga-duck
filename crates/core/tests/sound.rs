//! What is heard while people play with it. Every scene is played without pictures, its sounds are made and mixed as the
//! shells mix them, and what comes out is measured the way ears would judge it. When, what and why: docs/sound.md.
//!
//! `GAGA_LISTEN=DIR cargo test -p gaga-core --test sound -- --nocapture` prints every score, and writes DIR/NAME.wav.
use gaga_core::acts;
use gaga_core::brain::Wish;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::look;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::synth::{self, Cue, Sound, RATE};
use gaga_core::util::Now;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const FRAME: f64 = 1.0 / 60.0;

thread_local! {
    /// 0: one step takes as long as the next. Any other number: each takes another time, as on a busy computer.
    static DICE: Cell<u32> = const { Cell::new(0) };
}
/// How long the next step takes, in seconds.
fn beat() -> f64 {
    let n = DICE.get();
    if n == 0 {
        return FRAME;
    }
    DICE.set(((n * 1_103 + 12_289) % 65_521).max(1));
    0.006 + 0.030 * (n % 101) as f64 / 100.0
}

/// Monday, 18 January 2027, in China.
fn at(hour: u8, minute: u8) -> Now {
    Now { unix: 1_800_201_600.0 + hour as f64 * 3600.0 + minute as f64 * 60.0, hour, minute, month: 1, day: 18, weekday: 1 }
}

/// Somebody sits there, plays with it, and hears it.
struct Ear {
    p: Pet,
    from: Now,
    t: f64,
    heard: Vec<(f32, Cue)>,
}

impl Ear {
    /// It has been living here for weeks; or it is still in its egg.
    fn new(from: Now, born: bool) -> Ear {
        let mut p = Pet::new(7, from);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
        p.spot = Vec2::new(1000.0, 860.0);
        p.settings.sound = true;
        if born {
            (p.memory.born, p.memory.knows) = (from.unix - 5e6, u8::MAX);
            p.come_home();
            p.home = p.spot;
            p.mood.set(70.0);
        } else {
            p.begin();
        }
        let mut e = Ear { p, from, t: 0.0, heard: vec![] };
        e.near();
        e
    }
    fn by_day() -> Ear {
        Ear::new(at(15, 0), true)
    }
    /// They have just used its menu: so it is heard.
    fn near(&mut self) {
        self.p.command(0);
    }
    fn listen(&mut self) {
        let t = self.t as f32;
        self.heard.extend(self.p.cues().into_iter().map(|c| (t + c.delay, c)));
    }
    fn step(&mut self) {
        let dt = beat();
        self.t += dt;
        self.p.world.quiet = 1.0;
        self.p.tick(dt as f32, self.from.later(self.t));
        self.p.asks();
        self.listen();
    }
    fn run(&mut self, secs: f32) {
        let end = self.t + secs as f64 - 0.5 * FRAME;
        while self.t < end {
            self.step();
        }
    }
    /// Until that is over, at most so long.
    fn through(&mut self, act: &str, most: f32) {
        let end = self.t + most as f64;
        while self.p.doing() == act && self.t < end {
            self.step();
        }
    }
    fn act(&mut self, name: &str, with: &str, secs: f32) {
        self.near();
        self.p.play(acts::by_name(name, with).unwrap_or_else(|| panic!("no act {name} {with}")), 0.3);
        self.run(secs);
    }
    /// Takes hold there, draws it so many pixels away, and lets go.
    fn pull(&mut self, spot: Vec3, by: Vec2, secs: f32) {
        self.p.frame();
        let at = self.p.where_is(spot);
        self.p.pointer(Pointer::Move(at));
        assert!(self.p.pointer(Pointer::Down(at)), "nothing there to take hold of");
        self.listen();
        let n = (secs as f64 / FRAME) as usize;
        for i in 1..=n {
            self.p.pointer(Pointer::Move(at + by * (i as f32 / n as f32).min(1.0)));
            self.step();
        }
        self.p.pointer(Pointer::Up(at + by));
        self.listen();
    }
}

/// From there towards the middle of the duck until skin is met.
fn onto(from: Vec3, to: Vec3) -> Vec3 {
    let (mut p, way) = (from, (to - from).normalize());
    for _ in 0..200 {
        p += way * look::skin(p) * 0.8;
    }
    p
}
/// Places to pinch, and the way to pull: cheek, belly, crown, wing, beak, foot.
fn places() -> [(Vec3, Vec2); 6] {
    let body = look::HIP.y;
    [
        (onto(Vec3::new(1.4, look::CHEEK[1], 1.0), Vec3::new(0.15, look::CHEEK[1], 0.1)), Vec2::new(55.0, 0.0)),
        (onto(Vec3::new(0.1, body + 0.24, 2.0), Vec3::new(0.0, body + 0.24, 0.0)), Vec2::new(0.0, 55.0)),
        (onto(Vec3::new(0.05, look::NECK.y + 2.0, 0.8), Vec3::new(0.0, look::NECK.y + 0.4, 0.0)), Vec2::new(0.0, -45.0)),
        (onto(Vec3::new(1.6, body + 0.30, 0.1), Vec3::new(0.0, body + 0.30, 0.0)), Vec2::new(40.0, 0.0)),
        (onto(Vec3::new(0.05, look::JAW.y + 0.05, 2.0), look::JAW), Vec2::new(0.0, 6.0)),
        (look::ANKLE + Vec3::new(0.0, 0.05 - look::ANKLE.y, 0.16), Vec2::new(40.0, 0.0)),
    ]
}

/// One of the bigger things it does by itself, from beginning to end.
fn film(name: &str) -> Ear {
    let mut e = Ear::by_day();
    e.act("big", name, 0.0);
    let act = e.p.doing();
    e.through(act, 40.0);
    e
}

/// Every scene by its name, and what people do in it.
const SCENES: &[(&str, fn() -> Ear)] = &[
    ("pinch", || {
        let mut e = Ear::by_day();
        e.run(0.5);
        for (spot, way) in places() {
            e.pull(spot, way, 0.45);
            e.run(2.4);
        }
        e
    }),
    ("carry", || {
        let mut e = Ear::by_day();
        e.run(0.5);
        let (cheek, _) = places()[0];
        e.pull(cheek, Vec2::new(180.0, -220.0), 1.6);
        e.run(3.0);
        e
    }),
    ("hatch", || {
        let mut e = Ear::new(at(15, 0), false);
        e.run(13.0);
        e
    }),
    ("feed", || {
        let mut e = Ear::by_day();
        for food in 0..gaga_core::props::food::NAMES.len() {
            e.act("feed", &food.to_string(), 0.0);
            e.through("feed", 20.0);
        }
        e
    }),
    ("catch", || {
        let mut e = Ear::by_day();
        e.act("catch", "itself", 0.0);
        e.through("catch", 60.0);
        e
    }),
    ("rope", || {
        let mut e = Ear::by_day();
        e.p.wish(Wish::Rope);
        // It presses when it hears the peep to jump to, thirty times (see rope.rs).
        let (mut due, mut seen, mut jumps) = (vec![], 0, 0);
        while e.t < 50.0 {
            e.step();
            if e.t > 1.5 && jumps == 0 {
                (jumps, due) = (1, vec![e.t]);
            }
            for (at, c) in &e.heard[std::mem::replace(&mut seen, e.heard.len())..] {
                let calls = c.sound == Sound::Peep && [0.72, 0.36].iter().any(|g| (c.gain - g).abs() < 1e-3);
                let jump = if calls || c.sound == Sound::Ga && (c.pitch - 1.75).abs() < 1e-3 { 0.02 } else if c.sound == Sound::Sneeze { 0.45 / c.pitch } else { continue };
                if jumps < 30 {
                    (jumps, due) = (jumps + 1, vec![(at + jump) as f64]);
                }
            }
            if due.iter().any(|d| *d <= e.t) {
                due.clear();
                let q = e.p.spot + Vec2::new(0.4, -0.5) * e.p.unit();
                e.p.pointer(Pointer::Down(q));
                e.p.pointer(Pointer::Up(q));
                e.listen();
            }
            if e.t > 5.0 && e.p.doing() != "rope" {
                break;
            }
        }
        e
    }),
    ("brood", || {
        let mut e = Ear::by_day();
        e.act("brood", "8", 0.0);
        e.through("brood", 45.0);
        e
    }),
    // (The one with the hiccups is longer.)
    ("hiccups", || film("hiccups")),
    ("snow", || film("snow")),
    ("watched", || film("watched")),
    ("cocoa", || film("cocoa")),
    ("tophat", || film("tophat")),
    ("book", || film("book")),
    ("owl", || film("owl")),
    ("flower", || film("flower")),
    ("corn", || film("corn")),
    ("flap", || film("flap")),
    ("fly", || film("fly")),
    ("upend", || film("upend")),
    ("fish", || film("fish")),
    ("parcel", || film("parcel")),
    ("hat", || film("hat")),
    ("wink", || film("wink")),
    ("sign", || {
        let mut e = Ear::by_day();
        e.p.command(id::SIGN);
        e.run(6.0);
        e.p.command(id::SIGN_DOWN);
        e.run(5.0);
        e
    }),
    ("calendar", || {
        // They want to see it now. (When the year really ends, it plays that without a sound, like all it does by itself.)
        let mut e = Ear::by_day();
        e.run(0.5);
        e.p.command(id::EVE);
        e.run(30.0);
        e
    }),
    ("leave", || {
        let mut e = Ear::by_day();
        e.p.mood.set(0.0);
        e.act("leave", "", 0.0);
        e.through("leave", 40.0);
        e.run(4.0);
        e
    }),
    ("home", || {
        let mut e = Ear::by_day();
        e.act("back", "", 0.0);
        e.through("back", 40.0);
        e
    }),
    ("bed", || {
        let mut e = Ear::new(at(22, 45), true);
        e.act("sleep", "", 60.0);
        e
    }),
    ("dream", || {
        let mut e = Ear::new(at(23, 50), true);
        e.act("sleep", "asleep", 0.0);
        for _ in 0..5 {
            e.near();
            e.run(60.0);
        }
        e
    }),
    ("morning", || {
        let mut e = Ear::new(at(8, 5), true);
        e.act("sleep", "morning day", 0.0);
        e.through("sleep", 20.0);
        e
    }),
    ("rain", || {
        let mut e = Ear::by_day();
        e.p.mood.set(0.0);
        e.act("gloom", "", 20.0);
        e
    }),
    ("hello", || {
        let mut e = Ear::by_day();
        for way in ["drowsy", "stretch", "late", "behind", "hop", "settle", "yawn", "long", "pop", "wrong", "tiny", "eye", "stand", "jump", "film"] {
            e.act("hello", way, 0.0);
            e.through("hello", 8.0);
        }
        e
    }),
    ("goodbye", || {
        let mut e = Ear::by_day();
        e.act("here", "", 3.0);
        e.act("bye", "", 2.0);
        e.act("bye", "quit", 2.0);
        e
    }),
];

/// One channel, as the shells mix it.
fn mix(score: &[(f32, Cue)]) -> Vec<f32> {
    let mut out = vec![0.0f32; RATE as usize];
    let mut takes = [0; Sound::COUNT];
    for (at, cue) in score {
        let take = &mut takes[cue.sound as usize];
        let (x, speed) = (synth::render(cue, *take), cue.speed().clamp(0.25, 4.0));
        *take += 1;
        let (from, n) = ((at.max(0.0) * RATE as f32) as usize, ((x.len() - 1) as f32 / speed) as usize);
        out.resize(out.len().max(from + n + RATE as usize / 2), 0.0);
        for (i, o) in out[from..from + n].iter_mut().enumerate() {
            let q = i as f32 * speed;
            let (a, b) = (x[q as usize], x[q as usize + 1]);
            *o += cue.gain.clamp(0.0, 1.0) * (a + (b - a) * q.fract());
        }
    }
    out
}

/// Squares, weighted as ITU-R BS.1770 weights them, of every hundredth of a second.
fn power(x: &[f32]) -> Vec<f64> {
    let filter = |b: [f64; 3], a: [f64; 2]| {
        let mut z = [0.0; 2];
        move |x: f64| {
            let y = b[0] * x + z[0];
            z = [b[1] * x - a[0] * y + z[1], b[2] * x - a[1] * y];
            y
        }
    };
    let mut head = filter([1.530_841_2, -2.650_98, 1.169_079_1], [-1.663_655_1, 0.712_595_4]);
    let mut deep = filter([1.0, -2.0, 1.0], [-1.989_169_7, 0.989_199]);
    x.chunks(RATE as usize / 100).map(|c| c.iter().map(|v| deep(head(*v as f64)).powi(2)).sum::<f64>() / c.len() as f64).collect()
}
fn db(p: f64) -> f64 {
    10.0 * p.max(1e-12).log10() - 0.691
}
fn over(p: &[f64], n: usize) -> impl Iterator<Item = f64> + '_ {
    p.windows(n.min(p.len())).map(move |w| w.iter().sum::<f64>() / w.len() as f64)
}
/// The loudest tenth of a second.
fn top(p: &[f64]) -> f64 {
    db(over(p, 10).fold(0.0, f64::max))
}
/// How loud all of it is on the whole. Silence in between does not count, nor what is much quieter than the rest.
fn whole(p: &[f64]) -> f64 {
    let all: Vec<f64> = over(p, 40).step_by(10).filter(|v| db(*v) > -70.0).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let gate = mean(&all) / 10.0;
    db(mean(&all.into_iter().filter(|v| *v > gate).collect::<Vec<_>>()))
}

struct Heard {
    name: &'static str,
    score: Vec<(f32, Cue)>,
    sound: Vec<f32>,
    top: f64,
    whole: f64,
}

/// All scenes, played once.
fn scenes() -> &'static [Heard] {
    static ALL: OnceLock<Vec<Heard>> = OnceLock::new();
    ALL.get_or_init(|| {
        let play = |&(name, scene): &(&'static str, fn() -> Ear)| {
            std::thread::spawn(move || {
                let score = scene().heard;
                let sound = mix(&score);
                let p = power(&sound);
                Heard { name, top: top(&p), whole: whole(&p), score, sound }
            })
        };
        let all: Vec<_> = SCENES.iter().map(play).collect();
        let all: Vec<_> = all.into_iter().map(|t| t.join().unwrap()).collect();
        println!("scene      sounds  seconds  loudest   whole   jump");
        for h in &all {
            let jump = h.sound.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            println!("{:9}  {:6}  {:7.1}  {:7.1}  {:6.1}  {jump:.3}", h.name, h.score.len(), h.sound.len() as f32 / RATE as f32, h.top, h.whole);
        }
        if let Ok(dir) = std::env::var("GAGA_LISTEN") {
            write(&dir, &all);
        }
        all
    })
}
fn write(dir: &str, all: &[Heard]) {
    std::fs::create_dir_all(dir).unwrap();
    for h in all {
        println!("\n{}", h.name);
        for (at, c) in &h.score {
            println!("{at:7.2}  {:?} {:.2} {:.2}", c.sound, c.pitch, c.gain);
        }
        let bytes = h.sound.len() as u32 * 2;
        let mut f = b"RIFF".to_vec();
        f.extend((36 + bytes).to_le_bytes());
        f.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
        f.extend([RATE, RATE * 2].iter().flat_map(|v| v.to_le_bytes()));
        f.extend(b"\x02\0\x10\0data");
        f.extend(bytes.to_le_bytes());
        f.extend(h.sound.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
        std::fs::write(format!("{dir}/{}.wav", h.name), f).unwrap();
    }
}

/// No screen gives steps of the same length, a busy computer least of all: who asks with the wrong one whether a moment has
/// just passed hears it twice, or never.
#[test]
fn each_moment_is_heard_once_however_uneven_the_steps() {
    // Chance, a swing that dies away or the way it goes may have one more or less here; "": in all of the scene.
    const FREE: [(&str, &str); 9] =
        [("pinch", ""), ("catch", ""), ("rope", ""), ("rain", ""), ("dream", ""), ("leave", "Step"), ("hatch", "Thud"), ("fly", "Flap"), ("feed", "Chew")];
    let play = |scene: fn() -> Ear, dice: u32| {
        DICE.set(dice);
        let mut n = BTreeMap::new();
        for (_, c) in scene().heard {
            *n.entry(format!("{:?}", c.sound)).or_insert(0) += 1;
        }
        n
    };
    let of = |&(name, scene): &(&'static str, fn() -> Ear)| {
        std::thread::spawn(move || {
            let even = play(scene, 0);
            for dice in [577, 1731, 4039] {
                let other = play(scene, dice);
                for sound in even.keys().chain(other.keys()) {
                    let [a, b] = [&even, &other].map(|n| n.get(sound).copied().unwrap_or(0));
                    assert!(a == b || FREE.contains(&(name, sound.as_str())), "{name}: {sound} {a} times, {b} with uneven steps ({dice})");
                }
            }
        })
    };
    let all: Vec<_> = SCENES.iter().filter(|s| !FREE.contains(&(s.0, ""))).map(of).collect();
    for t in all {
        t.join().unwrap();
    }
}

/// The loudest tenth of a second in ten seconds is never louder than the big quack, whatever happens in them.
#[test]
fn nothing_is_louder_than_a_quack() {
    let quack = (0..8).map(|t| top(&power(&synth::make(Sound::Quack, t)))).fold(f64::MIN, f64::max);
    for h in scenes() {
        assert!(h.top <= quack, "{}: {:.1} dB, a quack has {quack:.1}", h.name, h.top);
    }
}

/// Nobody has to reach for the volume when it does something else. What it does in a low voice on purpose, when it dreams,
/// is sad, leaves, or has just come home, and the two films that are quiet but for one thing, may be softer still.
#[test]
fn all_scenes_are_about_as_loud() {
    const LOW: [&str; 7] = ["leave", "home", "rain", "goodbye", "dream", "hat", "wink"];
    let (low, all): (Vec<&Heard>, Vec<&Heard>) = scenes().iter().partition(|h| LOW.contains(&h.name));
    let most = all.iter().map(|h| h.whole).fold(f64::MIN, f64::max);
    assert!(all.len() >= 10);
    for h in &all {
        assert!(h.whole >= most - 6.0, "{}: {:.1} dB, the loudest has {most:.1}", h.name, h.whole);
    }
    for h in low {
        assert!((most - 20.0..most).contains(&h.whole), "{}: {:.1} dB, the loudest has {most:.1}", h.name, h.whole);
    }
}

/// Twenty times in a row, on the same spot, each before the last one has faded: it gets tired rather than louder.
#[test]
fn twenty_pinches_do_not_get_louder() {
    for (i, (spot, way)) in places().into_iter().enumerate().filter(|(i, _)| *i != 4) {
        let mut e = Ear::by_day();
        e.run(0.5);
        let mut from = vec![];
        for _ in 0..20 {
            from.push(e.t);
            e.pull(spot, way, 0.25);
            e.run(0.35);
        }
        from.push(e.t);
        let x = mix(&e.heard);
        let part = |a: usize, b: usize| power(&x[(from[a] * RATE as f64) as usize..(from[b] * RATE as f64) as usize]);
        let (first, last) = (part(0, 5), part(15, 20));
        println!("pinch {i}: whole {:.1} -> {:.1}, loudest {:.1} -> {:.1}", whole(&first), whole(&last), top(&first), top(&last));
        assert!(whole(&last) <= whole(&first) + 0.5 && top(&last) <= top(&first) + 1.0, "pinch {i}");
    }
}

/// How much the sharpest step from one sample to the next stands out from all others within a millisecond, and where. What
/// is sharp by nature has many of them; a sound that is cut off has one.
fn click(x: &[f32]) -> (f32, usize) {
    let d: Vec<f32> = x.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let ms = RATE as usize / 1000;
    let stands_out = |i: usize| {
        let most = |d: &[f32]| d.iter().cloned().fold(0.002, f32::max);
        d[i] / most(&d[i.saturating_sub(ms)..i.saturating_sub(1)]).max(most(&d[(i + 2).min(d.len())..(i + ms).min(d.len())]))
    };
    (0..d.len()).filter(|i| d[*i] > 0.01).map(|i| (stands_out(i), i)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a })
}
/// No clicks; and nothing pushes the speaker out of its middle.
#[test]
fn nothing_clicks() {
    // This is what one looks like: a voice cut off in the middle.
    let mut cut = synth::make(Sound::Hum, 0);
    let (peak, _) = cut.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
    cut[peak..].fill(0.0);
    assert!(click(&cut).0 > 9.0, "{:?}", click(&cut));
    for h in scenes() {
        let (much, at) = click(&h.sound);
        let mean = h.sound.iter().sum::<f32>() / h.sound.len() as f32;
        println!("{:9} {much:4.1} times the next one, at {:.2} s; mean {mean:.6}", h.name, at as f32 / RATE as f32);
        assert!(much < 4.5 && mean.abs() < 1e-4, "{}", h.name);
    }
}

/// After its bedtime it is less than half as loud, all by itself, in every shell; also when they have woken it, feed it, or
/// meet it for the first time in the middle of the night.
#[test]
fn at_night_it_is_quiet() {
    let ear = |hour, minute, born| Ear::new(at(hour, minute), born);
    let day = ear(15, 0, true).p.volume();
    let quiet = |e: &Ear, when: &str| {
        let night = e.p.volume();
        assert!(day > 0.0 && (0.35..=0.5).contains(&(night / day)), "{when}: {night}, by day {day}");
    };
    quiet(&ear(23, 45, true), "in bed");
    let mut e = ear(23, 45, true);
    e.run(1.0);
    e.p.command(id::UP);
    e.run(12.0);
    assert!(!e.p.asleep(), "{}", e.p.doing());
    quiet(&e, "woken");
    e.p.wish(Wish::Eat(0));
    e.run(3.0);
    assert_eq!(e.p.doing(), "feed");
    quiet(&e, "at a meal");
    quiet(&ear(23, 45, false), "just out of its egg");
}
