//! What does a duck cost that nobody plays with?
//!
//!   studio rest [MINUTES] [SCALE] [ACT] [WITH]
//!                                        it lives by itself, in quick motion, once when nobody has touched the computer for
//!                                        a while and once beside people at work: how many pictures a second it asks for,
//!                                        who asks, how many of them show something new, and what all that costs. With an
//!                                        act: only that ("sleep asleep", "rope game": a robot jumps). "young": its first day
//!   studio memory [SCALE] [ACT] [WITH]   how many bytes it keeps: awake, falling asleep, asleep, woken, out and home again.
//!                                        With an act: only that, how many at most, and how many are left once it is over
//!   studio same [MINUTES] [SCALE] [ACT] [WITH]
//!                                        the same life drawn twice: by the pet, which leaves alone what has hardly moved,
//!                                        and from scratch. How far is one from the other? The worst places enlarged in
//!                                        shots/same.png
//!   studio pages [SCALE] [DIR]           asleep it turns up pictures it has drawn before. The one that is furthest from what
//!                                        there is to see at that moment: DIR/page.png; that moment drawn: DIR/drawn.png; what
//!                                        lies between them, eight times as strong: DIR/differ.png. All three times as large
use crate::clock::spent;
use gaga_core::canvas::Canvas;
use gaga_core::glam::Vec2;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::synth::Sound;
use gaga_core::util::Now;
use std::collections::BTreeMap;

const SEEDS: u64 = 4;

/// An act by its name, and with what.
pub type What<'a> = Option<(&'a str, &'a str)>;

/// Its hello is not what we want to see.
fn early(what: What) -> f32 {
    if what.is_some_and(|w| w.0 != "young") { 1.0 } else { 20.0 }
}

struct Life {
    pet: Pet,
    now: Now,
    t: f32,
    /// Somebody works at the computer.
    works: bool,
    /// When it is to be clicked at.
    clicks: Vec<f32>,
}

impl Life {
    fn new(seed: u64, scale: f32, what: What) -> Self {
        let mut l = Life::free(seed, scale);
        if let Some(("young", _)) = what {
            l.pet.memory.born = l.now.unix;
        } else if let Some((act, with)) = what {
            if act == "sleep" {
                l.now.hour = 23;
            }
            l.pet.tick(0.01, l.now);
            l.pet.play(gaga_core::acts::by_name(act, with).expect("no such act"), 0.3);
            if act == "rope" {
                l.clicks.push(1.3);
            }
        }
        l
    }
    fn free(seed: u64, scale: f32) -> Self {
        let now = Now { unix: 1.79e9, hour: 14, minute: 0, month: 12, day: 26, weekday: 6 };
        let mut pet = Pet::new(seed, now);
        pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0 * scale, h: 1040.0 * scale, scale }];
        pet.spot = Vec2::new(1500.0, 1000.0) * scale;
        pet.memory.born = 1.78e9;
        pet.begin();
        Life { pet, now, t: 0.0, works: true, clicks: vec![] }
    }
    fn goes_on(&self, minutes: f32, what: What) -> bool {
        self.t < early(what) + minutes * 60.0 / SEEDS as f32 && what.is_none_or(|w| w.0 == "young" || self.pet.doing() == w.0)
    }
    /// One beat, as the pet wishes. Returns its length.
    fn beat(&mut self) -> f32 {
        let dt = 1.0 / self.pet.pace().max(1.0);
        self.t += dt;
        self.now = self.now.later(dt as f64);
        self.pet.world.quiet = if self.works { 10.0 } else { 100.0 };
        self.pet.tick(dt, self.now);
        self.pet.asks();
        // Whoever plays with a rope presses when the chicks peep. (That peep has a loudness of its own: acts/rope/beat.rs.)
        for c in self.pet.cues() {
            if self.pet.doing() == "rope" && c.sound == Sound::Peep && [0.72, 0.36].iter().any(|g| (c.gain - g).abs() < 1e-3) {
                self.clicks.push(self.t + c.delay + 0.03);
            }
        }
        if self.clicks.iter().any(|c| *c <= self.t) {
            self.clicks.retain(|c| *c > self.t);
            let at = self.pet.spot + Vec2::new(0.4, -0.5) * self.pet.unit();
            self.pet.pointer(Pointer::Down(at));
            self.pet.pointer(Pointer::Up(at));
        }
        dt
    }
}

/// Beats, seconds, seconds of work.
type Sum = [f64; 3];

pub fn rest(minutes: f32, scale: f32, what: What) {
    println!("Nobody has touched the computer for a while:");
    live(minutes, scale, what, false);
    println!("Beside people at work:");
    live(minutes, scale, what, true);
}

fn live(minutes: f32, scale: f32, what: What, works: bool) {
    // Others work on this computer too. The same life three times: the shortest time of each beat is its own.
    let mut beats: Vec<(f32, bool, [&'static str; 2], f64, f64)> = Vec::new();
    let mut pages = (0, 0, false);
    for round in 0..3 {
        let mut i = 0;
        for seed in 0..SEEDS {
            let mut l = Life { works, ..Life::new(seed, scale, what) };
            while l.goes_on(minutes, what) {
                let who = l.pet.wants().0;
                let a = spent();
                let dt = l.beat();
                let b = spent();
                let same = l.pet.frame().same;
                let (tick, draw) = (b - a, spent() - b);
                pages = pages.max(l.pet.pages());
                if l.t < early(what) {
                    continue;
                }
                if round == 0 {
                    beats.push((dt, same, [who, l.pet.doing()], tick, draw));
                } else {
                    let o = &mut beats[i];
                    (o.3, o.4) = (o.3.min(tick), o.4.min(draw));
                }
                i += 1;
            }
        }
    }
    let mut lists: [BTreeMap<String, Sum>; 4] = Default::default();
    for (dt, same, [who, name], tick, draw) in &beats {
        let keys = [format!("{:.0} a second", 1.0 / dt), format!("for {who}"), if *same { "same" } else { "new" }.into(), name.to_string()];
        for (l, k) in lists.iter_mut().zip(keys) {
            let e = l.entry(k).or_default();
            *e = [e[0] + 1.0, e[1] + *dt as f64, e[2] + tick + draw];
        }
    }
    let all = lists[0].values().fold([0.0; 3], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
    let tick: f64 = beats.iter().map(|b| b.3).sum();
    println!("{:.0} minutes at {:.0}%: {:.1} beats a second, {:.2} ms of work in a second ({:.2} of them thinking): {:.2}% of a core", all[1] / 60.0, scale * 100.0,
        all[0] / all[1], all[2] / all[1] * 1e3, tick / all[1] * 1e3, all[2] / all[1] * 100.0);
    if pages.0 > 0 {
        let mut l: Vec<f64> = beats.iter().map(|b| b.4 * 1e3).collect();
        l.sort_by(f64::total_cmp);
        let of = |k: f64| l[(l.len() as f64 * k) as usize];
        println!("a flip-book of {} pages, {:.2} MB; one picture in two takes {:.3} ms, one in ten more than {:.3}, one in a hundred more than {:.3}", pages.0, pages.1 as f64 / 1e6, of(0.5), of(0.9), of(0.99));
    }
    for l in lists {
        let mut l: Vec<_> = l.into_iter().collect();
        l.sort_by(|a, b| b.1[2].total_cmp(&a.1[2]));
        for (k, s) in l.iter().take(12) {
            println!("  {k:14} {:5.1}% of the time {:5.1}% of the beats {:5.1}% of the work, {:.3} ms each", s[1] / all[1] * 100.0, s[0] / all[0] * 100.0, s[2] / all[2] * 100.0, s[2] / s[0] * 1e3);
        }
        println!();
    }
}

/// The same duck through a day: what it keeps, and the most it has needed on the way there.
pub fn memory(scale: f32, what: What) {
    let mb = |n: usize| n as f64 / 1e6;
    if let Some((name, with)) = what {
        let mut l = Life::free(1, scale);
        let live = |l: &mut Life, secs: f32, act: &str| {
            let until = l.t + secs;
            while l.t < until && (act.is_empty() || l.pet.doing() == act) {
                l.beat();
                l.pet.frame();
            }
            (crate::heap::live(), crate::heap::peak(), l.pet.doing())
        };
        if matches!(name, "leave" | "away" | "back") {
            l.pet.mood.level = 0.0;
        }
        let (before, ..) = live(&mut l, 4.0, "");
        l.pet.play(gaga_core::acts::by_name(name, with).expect("no such act"), 0.3);
        // (The little scenes go by names of their own.)
        l.beat();
        let own = l.pet.doing();
        let (_, most, _) = live(&mut l, 45.0, own);
        let at = l.t - 4.0;
        l.pet.play(gaga_core::acts::by_name("idle", "").expect("it stands"), 0.3);
        let (after, ..) = live(&mut l, 6.0, "idle");
        println!("{:24} {:6.2} MB, at most {:6.2} in its {at:4.1} s, {:+6.2} left", format!("{name} {with}"), mb(before), mb(most), mb(after) - mb(before));
        return;
    }
    let before = crate::heap::live();
    let mut l = Life::free(1, scale);
    let say = |l: &mut Life, what: &str, secs: f32| {
        let until = l.t + secs;
        while l.t < until {
            l.beat();
            l.pet.frame();
        }
        let (n, own, _) = l.pet.pages();
        let c = l.pet.frame();
        println!("{what:28} {:6.2} MB, at most {:6.2} on the way; the canvas is {} x {}; {n} pages, {:.2} MB", mb(crate::heap::live() - before), mb(crate::heap::peak() - before), c.body.w, c.body.h, mb(own));
    };
    say(&mut l, "awake", 60.0);
    l.now.hour = 23;
    l.pet.play(gaga_core::acts::by_name("sleep", "").expect("it sleeps"), 0.3);
    say(&mut l, "in bed, asleep for a second", 3.5);
    say(&mut l, "asleep for a minute", 60.0);
    l.pet.pointer(Pointer::Down(l.pet.spot - Vec2::new(0.0, 0.8) * l.pet.unit()));
    say(&mut l, "pinched", 0.5);
    l.pet.pointer(Pointer::Up(l.pet.spot));
    say(&mut l, "asleep again", 30.0);
    l.now.hour = 9;
    l.pet.play(gaga_core::acts::by_name("idle", "").expect("it stands"), 0.3);
    say(&mut l, "awake again", 10.0);
    // What needs a wide picture: the game with the snacks, the way out to the reeds, the way home.
    l.pet.play(gaga_core::acts::by_name("catch", "").expect("it plays"), 0.3);
    say(&mut l, "catching snacks", 15.0);
    l.pet.play(gaga_core::acts::by_name("idle", "").expect("it stands"), 0.3);
    say(&mut l, "awake after that", 10.0);
    l.pet.mood.level = 0.0;
    l.pet.play(gaga_core::acts::by_name("leave", "").expect("it leaves"), 0.3);
    say(&mut l, "on its way out", 30.0);
    say(&mut l, "gone", 30.0);
    l.now = l.now.later(3700.0);
    say(&mut l, "on its way home", 40.0);
    say(&mut l, "home again", 60.0);
}

/// The largest and the mean difference of two pictures, and where the largest is.
fn differ(a: &Canvas, b: &Canvas) -> (u8, f64, usize) {
    let (mut most, mut sum, mut at) = (0, 0u64, 0);
    for (i, (p, q)) in a.px.iter().zip(&b.px).enumerate() {
        if p != q {
            let d = p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap();
            sum += d as u64;
            if d > most {
                (most, at) = (d, i);
            }
        }
    }
    (most, sum as f64 / a.px.len() as f64, at)
}

pub fn pages(scale: f32, dir: &str) {
    const ZOOM: usize = 3;
    // Two of them live the same life. One draws everything from scratch.
    let what = Some(("sleep", "asleep night"));
    let (mut a, mut b) = (Life::new(0, scale, what), Life::new(0, scale, what));
    let mut worst: (f64, f32, u8, Canvas, Canvas) = Default::default();
    let (mut turned, mut all, mut sum) = (0, 0, 0.0);
    while a.t < 90.0 {
        a.beat();
        b.beat();
        b.pet.redraw();
        let (p, q) = (a.pet.frame().body.clone(), b.pet.frame().body);
        all += 1;
        if a.pet.pages().2 {
            let n = p.px.iter().zip(&q.px).filter(|(p, q)| p[3].max(q[3]) > 0).count();
            let (most, mean, _) = differ(&p, q);
            let mean = mean * p.px.len() as f64 / n as f64;
            (turned, sum) = (turned + 1, sum + mean);
            if mean > worst.0 {
                worst = (mean, a.t, most, p, q.clone());
            }
        }
    }
    let (mean, t, most, p, q) = worst;
    println!("{turned} of {all} pictures are pages, {:.2} steps out of 255 off; the worst after {t:.1} s: {mean:.2} steps, {most} in one place", sum / turned as f64);
    let on_grey = |p: &[u8; 4]| [0, 1, 2].map(|i| p[i] + ((255 - p[3]) as u32 * 150 / 255) as u8);
    let see = |name: &str, at: &dyn Fn(usize) -> [u8; 3]| {
        let mut s = crate::Sheet::new(p.w * ZOOM, p.h * ZOOM, [255; 3]);
        for (i, px) in s.px.iter_mut().enumerate() {
            *px = at(i / s.w / ZOOM * p.w + i % s.w / ZOOM);
        }
        s.save(&format!("{dir}/{name}.png"));
    };
    let (u, v) = (|i: usize| on_grey(&p.px[i]), |i: usize| on_grey(&q.px[i]));
    see("page", &u);
    see("drawn", &v);
    see("differ", &|i| [0, 1, 2].map(|c| u(i)[c].abs_diff(v(i)[c]).saturating_mul(8)));
}

pub fn same(minutes: f32, scale: f32, what: What) {
    let mut all = [0u64; 256];
    let (mut frames, mut same, mut pixels, mut sum) = (0, 0, 0u64, 0.0);
    let mut worst: Vec<(u8, String, Vec<[u8; 3]>)> = Vec::new();
    const R: i32 = 16;
    for seed in 0..SEEDS {
        let (mut a, mut b) = (Life::new(seed, scale, what), Life::new(seed, scale, what));
        let mut top = (0, String::new(), Vec::new());
        while a.goes_on(minutes, what) {
            a.beat();
            b.beat();
            b.pet.redraw();
            let doing = a.pet.doing();
            let (f, g) = (a.pet.frame(), b.pet.frame());
            assert_eq!((f.x, f.y, f.body.w, f.body.h), (g.x, g.y, g.body.w, g.body.h));
            frames += 1;
            same += f.same as u32;
            pixels += f.body.px.iter().filter(|p| p[3] > 0).count() as u64;
            for (p, q) in [(f.body, g.body), (f.air, g.air)] {
                for (p, q) in p.px.iter().zip(&q.px).filter(|(p, q)| p != q) {
                    all[p.iter().zip(q).map(|(x, y)| x.abs_diff(*y)).max().unwrap() as usize] += 1;
                }
                let (most, mean, at) = differ(p, q);
                sum += mean * p.px.len() as f64;
                if most > top.0 {
                    // Both on grey, and what lies between them.
                    let (cx, cy) = ((at % p.w) as i32, (at / p.w) as i32);
                    let see = |c: &Canvas, x: i32, y: i32| {
                        let p = if x < 0 || y < 0 || x >= c.w as i32 || y >= c.h as i32 { [0; 4] } else { c.px[y as usize * c.w + x as usize] };
                        [0, 1, 2].map(|i| p[i] + ((255 - p[3]) as u32 * 120 / 255) as u8)
                    };
                    let mut px = Vec::new();
                    for y in cy - R..cy + R {
                        for k in 0..3 {
                            for x in cx - R..cx + R {
                                let (u, v) = (see(p, x, y), see(q, x, y));
                                px.push(if k == 0 { u } else if k == 1 { v } else { [0, 1, 2].map(|i| u[i].abs_diff(v[i]).saturating_mul(4)) });
                            }
                        }
                    }
                    top = (most, format!("seed {seed}, {:.1} s, {}, at {cx} {cy}", a.t, doing), px);
                }
            }
        }
        worst.push(top);
    }
    let over = |n: usize| all[n..].iter().sum::<u64>();
    println!("{frames} pictures at {:.0}%, {:.1}% the same as the last one", scale * 100.0, same as f64 / frames as f64 * 100.0);
    println!("of all pixels of the duck {:.3}% differ from a picture drawn from scratch, by {:.4} on average", over(1) as f64 / pixels as f64 * 100.0, sum / pixels as f64);
    println!("largest difference {}; by more than 8: {:.4}%, 32: {:.4}%, 64: {:.5}%", all.iter().rposition(|n| *n > 0).unwrap_or(0),
        over(9) as f64 / pixels as f64 * 100.0, over(33) as f64 / pixels as f64 * 100.0, over(65) as f64 / pixels as f64 * 100.0);
    worst.sort_by_key(|w| std::cmp::Reverse(w.0));
    let zoom = 8;
    let (w, h) = (R as usize * 6 * zoom, R as usize * 2 * zoom + 8);
    let mut s = crate::Sheet::new(w, h * worst.len(), [255; 3]);
    for (n, (most, what, px)) in worst.iter().enumerate() {
        println!("  {}: {most}, {what}", n + 1);
        for (i, p) in px.iter().enumerate() {
            let (x, y) = (i % (R as usize * 6) * zoom, i / (R as usize * 6) * zoom + n * h);
            for v in y..y + zoom {
                s.px[v * w + x..][..zoom].fill(*p);
            }
        }
    }
    s.save("shots/same.png");
}
