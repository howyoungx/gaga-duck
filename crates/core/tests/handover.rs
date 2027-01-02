//! One scene hands its things on to the next, one beat of a scene to the next one, and nobody is to see where. What moves may move as
//! quickly as it likes. But what stood still, is somewhere else in the next picture (or gone, or all at once there), and stands still
//! again, has jumped; and that one sees, because nothing else stirs.
//!
//! So every act is played to its end and on into what comes after it, sixty pictures a second, and each picture is laid over the one
//! before. What has been found can be looked at:
//!     JUMPS=/some/folder cargo test --profile quick -p gaga-core --test handover
//! puts five pictures side by side there for each jump: it is between the third and the fourth. With ONLY=trip nothing else is looked at.
mod common;
use common::{at, there, Life, DESK};
use gaga_core::acts::{self, together::DEEDS};
use gaga_core::canvas::Canvas;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pointer};
use gaga_core::png;
use gaga_core::pond::Trip;
use gaga_core::props::food;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const FRAME: f64 = 1.0 / 60.0;
/// The screen is cut into tiles so wide, and what happens so many tiles away from one still counts as beside it. A step of so many pixels
/// is none: that far goes what is on its way slowly, too. (On a screen with a scale of 1.)
const TILE: f32 = 8.0;
const NEAR: i32 = 3;
const STEP: f32 = 2.0;
/// So much of a tile has to change (1: all of it, from black to white), and beside it so much less in the picture before and after.
const SEEN: f32 = 0.12;
const STILL: f32 = 0.25;
/// A jump is as large as so many tiles that have changed altogether. On the ground by its feet it takes more: whenever it stamps or lands
/// there, dust puffs out on both sides.
const LARGE: f32 = 5.0;
const DUST: f32 = 8.0;
/// Its head may be as quick as it likes, too. But it does not go so many pixels from one picture to the next and stand still after that,
/// not even so few. (Its forehead: there one sees that it turns about as well.)
const BROW: Vec3 = Vec3::new(0.0, 1.45, 0.62);
const JERK: f32 = 7.0;
const RESTS: f32 = 1.5;
/// So many seconds after a press what answers to that may jump.
const ANSWERS: f64 = 0.04;
/// Where one act of a trip takes over from the other nothing at all has a reason to stir: no tile changes by more than that.
const STIRS: f32 = 0.01;

/// These are none, though they look like it to somebody who counts pixels: how the film's name begins, from when to when in it, and what
/// one sees there.
const FINE: &[(&str, f64, f64, &str)] = &[
    ("keepy with 11 taps", 9.2, 9.4, "it runs into the upper edge of the screen, and is flat on that side at once"),
    ("rope end:splat", 0.78, 0.90, "from a pancake it springs up again, duang"),
    ("rope end:fly", 0.90, 1.00, "a chick lands on its head"),
    ("rope end:fly", 2.20, 2.30, "the board knocks that chick over"),
    ("rope end:hug", 0.27, 0.37, "its points fly up"),
    ("rope end:moustache", 0.25, 0.35, "its points fly up"),
    ("react wing", 0.75, 1.05, "it beats its wings"),
    ("big bubbles", 14.85, 15.00, "a soap bubble bursts"),
    ("big hiccups", 14.85, 15.00, "a soap bubble bursts"),
    ("brood 20", 28.80, 28.95, "it springs up from its egg, and the curl on its head knocks against the bubble"),
    ("sign turn:1", 2.60, 2.75, "it has turned the sign round in a leap, and lands"),
    ("balk peeks,gym", 3.30, 3.52, KNOCKS),
    ("balk deaf,gym", 3.38, 3.52, KNOCKS),
    ("balk gym.behind,gym", 3.10, 3.32, KNOCKS),
    ("the end of do gym,flex", 27.85, 28.00, KNOCKS),
    ("do gym,count+flex with a hand", 18.55, 18.70, KNOCKS),
    ("do hide,foot+early with a hand", 13.50, 13.65, KNOCKS),
    ("do hide,foot+early with a hand", 14.25, 14.40, KNOCKS),
    ("do read,stuck+page with a hand", 12.68, 12.83, KNOCKS),
    ("do read,lay+rise with a hand", 14.08, 14.23, KNOCKS),
    ("do read,hat", 28.68, 28.83, "plop, and its face looks out of the mouth of the fish"),
    ("do read,doze+hat with a hand", 16.28, 16.43, "plop, and its face looks out of the mouth of the fish"),
    ("balk read.out,read", 3.40, 3.55, "it whirls round once behind its book, and its feet with it"),
    ("balk read.roof,read", 3.70, 3.85, "it whirls round once behind its book, and its feet with it"),
    ("do hide,leak+screen with a hand", 16.50, 16.65, "its wing comes down, and out from behind its belly"),
    ("do belly,prone is cut short after 22", 21.95, 22.10, "just then it opens its eyes, and after the first picture of that it is cut short"),
    ("the end of do read,hat with the pointer", 28.68, 28.83, "plop, and its face looks out of the mouth of the fish"),
    ("the end of do hide,chicks", 19.85, 20.00, "it goes from one place to another behind its cloud, which is as white as its down"),
    ("egg", 2.85, 3.00, "it turns round in its egg, and the shell before it is as good as white there"),
    ("do photo,best", 18.30, 18.50, SHOOTS),
    ("do photo,best", 21.30, 21.45, SHOOTS),
    ("do photo,best", 24.25, 24.40, SHOOTS),
    ("do photo,best", 27.22, 27.38, SHOOTS),
    ("the end of do photo,nice", 24.25, 24.40, SHOOTS),
    ("the end of do photo,nice", 27.22, 27.38, SHOOTS),
    ("balk bowls.stack,bowls", 0.25, 0.55, "a bowl lands on its head, and one more, and pushes that down"),
    ("balk bowls.stack,bowls", 2.35, 2.50, "a bowl lands on its head, and one more, and pushes that down"),
    ("do pump,leak", 16.95, 17.15, "the hose drops out of its beak"),
    ("do pump,leak", 18.95, 19.15, "the hose drops out of its beak"),
    ("the end of do pump,hic", 30.50, 30.65, "its curl was full of air, and bursts"),
    ("balk bike.tyre,bike", 4.18, 4.32, KNOCKS),
    ("do bike,sits", 19.20, 19.35, "it sees that nobody holds it any more"),
    ("do cake,dot", 6.65, 6.80, "it lands on the dough with its behind"),
    ("do cake,dot", 43.50, 43.65, LAUGHS),
    ("the end of do cake,flat", 44.10, 44.25, LAUGHS),
    ("do sing,runs", 25.00, 25.15, "the note runs right under its beak"),
    ("do school,back", 2.75, 2.90, CHALK),
    ("do school,back", 36.45, 36.60, CHALK),
    ("the end of do school,nap", 36.45, 36.60, CHALK),
    ("balk deaf,school", 5.35, 5.50, CHALK),
    ("balk peeks,school", 5.35, 5.50, CHALK),
    ("balk deflates,school", 5.05, 5.20, CHALK),
    ("care 3", 12.20, 13.40, "it laughs so that all of it shakes"),
    ("do cake,flat is cut short after 6", 5.95, 6.10, LEAPS),
    ("do cake,dot is cut short after 9", 8.95, 9.10, LEAPS),
    ("do cake,dot is cut short after 12", 11.95, 12.10, LEAPS),
    ("do cake,dot is cut short after 18", 17.95, 18.10, LEAPS),
    ("do bike,sits is cut short after 26", 25.95, 26.10, LEAPS),
    ("do bike,brakes is cut short after 26", 25.95, 26.10, LEAPS),
    ("food 4 is held at 2.8, 1.6", 3.78, 3.93, "it stretches its neck, and gets there with three pixels in a picture"),
    ("visit", 0.50, 1.15, "somebody knocks at the door, and it shakes"),
    ("visit peek+corn", 24.10, 24.25, KNOCKS),
    ("plate", 0.95, 1.05, KNOCKS),
    ("claw task_failed", 4.45, 4.60, KNOCKS),
];
const SHOOTS: &str = "that is the shutter: the corners of the finder light up";
const LEAPS: &str = "it leaps up, as fast as it can, and in the first picture of that it is cut short";
const LAUGHS: &str = "the red dot is there, and the chicks burst out laughing";
const CHALK: &str = "there is something else on the board now";
/// (Whatever the bubble hangs over pushes it aside at once: it never covers the curl.)
const KNOCKS: &str = "it straightens up, and the curl on its head knocks against the bubble";

/// These scenes are still being made. Whoever has finished one takes it off this list, and then it is looked at, too.
const LATER: &[&str] = &[];

/// One picture as people see it on the desktop, colours times alpha.
#[derive(Clone)]
struct Shot {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    px: Vec<[u8; 4]>,
}

impl Shot {
    fn take(l: &mut Life) -> Shot {
        let a = l.p.areas[0];
        let f = l.p.frame();
        let (w, h) = (f.body.w as i32, f.body.h as i32);
        let mut px = f.body.px.to_vec();
        for (q, o) in px.iter_mut().zip(&f.air.px).filter(|p| p.1[3] > 0) {
            let left = 255 - o[3] as u32;
            *q = std::array::from_fn(|c| (o[c] as u32 + (q[c] as u32 * left + 127) / 255).min(255) as u8);
        }
        // Nobody sees what is beyond the edge of the screen.
        let (left, right) = ((a.x as i32 - f.x).clamp(0, w), ((a.x + a.w) as i32 - f.x).clamp(0, w));
        for (y, row) in px.chunks_exact_mut(w as usize).enumerate() {
            let on = (a.y..a.y + a.h).contains(&((f.y + y as i32) as f32));
            row[..if on { left } else { w } as usize].fill([0; 4]);
            row[right as usize..].fill([0; 4]);
        }
        Shot { x: f.x, y: f.y, w, h, px }
    }
    fn at(&self, x: i32, y: i32) -> [u8; 4] {
        let (u, v) = (x - self.x, y - self.y);
        if u < 0 || v < 0 || u >= self.w || v >= self.h { [0; 4] } else { self.px[(v * self.w + u) as usize] }
    }
}

/// How different two pixels are. Less than a few levels nobody sees.
fn apart(a: [u8; 4], b: [u8; 4]) -> u32 {
    let by = (0..4).map(|c| a[c].abs_diff(b[c])).max().unwrap() as u32;
    if by > 6 { by } else { 0 }
}

/// How much each tile of the screen has changed from one picture to the next: 0 not at all, 1 all of it.
struct Change {
    left: i32,
    top: i32,
    w: i32,
    h: i32,
    by: Vec<f32>,
}

impl Change {
    fn new(a: &Shot, b: &Shot, tile: i32) -> Change {
        let (l, t) = (a.x.min(b.x), a.y.min(b.y));
        let (r, d) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
        let (left, top) = (l.div_euclid(tile), t.div_euclid(tile));
        let (w, h) = (r.div_euclid(tile) + 1 - left, d.div_euclid(tile) + 1 - top);
        let mut sum = vec![0u32; (w * h) as usize];
        let same = (a.x, a.w) == (b.x, b.w);
        for y in t..d {
            let row = |s: &Shot| (y >= s.y && y < s.y + s.h).then(|| ((y - s.y) * s.w) as usize..((y - s.y + 1) * s.w) as usize);
            let sum = &mut sum[((y.div_euclid(tile) - top) * w) as usize..][..w as usize];
            if let (true, Some(p), Some(q)) = (same, row(a), row(b)) {
                // (Most of it is as it was: whole pieces of a row at once.)
                for (k, (p, q)) in a.px[p].chunks(tile as usize).zip(b.px[q].chunks(tile as usize)).enumerate().filter(|(_, c)| c.0 != c.1) {
                    for (i, (p, q)) in p.iter().zip(q).enumerate() {
                        sum[((l + k as i32 * tile + i as i32).div_euclid(tile) - left) as usize] += apart(*p, *q);
                    }
                }
                continue;
            }
            for x in l..r {
                let (p, q) = (a.at(x, y), b.at(x, y));
                if p != q {
                    sum[(x.div_euclid(tile) - left) as usize] += apart(p, q);
                }
            }
        }
        let all = (tile * tile * 255) as f32;
        Change { left, top, w, h, by: sum.into_iter().map(|s| s as f32 / all).collect() }
    }
    fn of(&self, x: i32, y: i32) -> f32 {
        let (u, v) = (x - self.left, y - self.top);
        if u < 0 || v < 0 || u >= self.w || v >= self.h { 0.0 } else { self.by[(v * self.w + u) as usize] }
    }
}

/// How much one tile has changed if it may be `step` pixels off to any side.
fn moved(a: &Shot, b: &Shot, x: i32, y: i32, tile: i32, step: i32) -> f32 {
    let mut least = u32::MAX;
    let n = 2 * step + 1;
    // (Beginning with no step at all: most often that is it, and the others are left early.)
    for k in (0..n * n).map(|k| (k + n * n / 2) % (n * n)) {
        let (dx, dy) = (k % n - step, k / n - step);
        let mut sum = 0;
        for v in y * tile..(y + 1) * tile {
            sum += (x * tile..(x + 1) * tile).map(|u| apart(a.at(u + dx, v + dy), b.at(u, v))).sum::<u32>();
            if sum >= least {
                break;
            }
        }
        least = least.min(sum);
    }
    least as f32 / (tile * tile * 255) as f32
}

/// In the picture at `t` something has jumped.
struct Jump {
    t: f64,
    doing: [&'static str; 2],
    /// So many tiles' worth; and what it is.
    much: f32,
    what: String,
    /// Where on the screen: left, top, right, bottom.
    part: [i32; 4],
}

/// Looks at one picture after the other.
struct Eye {
    film: String,
    /// While it is closed, the film goes on without it.
    open: bool,
    /// For pictures of what it finds.
    folder: Option<String>,
    scale: f32,
    /// The last few pictures, what the duck did in them, and what has changed from each to the next.
    shots: Vec<Shot>,
    doing: Vec<&'static str>,
    changes: Vec<Change>,
    /// Where its head was in the last few pictures.
    heads: Vec<Vec2>,
    /// Seconds since the film began, and when somebody has last pressed something or let go of it.
    t: f64,
    touched: f64,
    jumps: Vec<Jump>,
}

impl Eye {
    fn new(l: &Life, film: &str) -> Self {
        let folder = std::env::var("JUMPS").ok();
        Eye { film: film.into(), open: true, folder, scale: l.p.areas[0].scale, shots: vec![], doing: vec![], changes: vec![], heads: vec![], t: 0.0, touched: -1.0, jumps: vec![] }
    }
    /// So many seconds go by, and nobody looks.
    fn skip(&mut self, l: &mut Life, secs: f64) {
        for _ in 0..(secs / FRAME).round() as usize {
            l.step(FRAME);
            self.t += FRAME;
        }
        (self.shots, self.doing, self.changes, self.heads) = (vec![], vec![], vec![], vec![]);
    }
    fn step(&mut self, l: &mut Life) {
        l.step(FRAME);
        self.t += FRAME;
        self.look(l);
    }
    fn go(&mut self, l: &mut Life, secs: f64) {
        (0..(secs / FRAME).round() as usize).for_each(|_| self.step(l));
    }
    fn tile(&self) -> i32 {
        (TILE * self.scale).round() as i32
    }
    fn look(&mut self, l: &mut Life) {
        if !self.open {
            return;
        }
        let s = Shot::take(l);
        if let Some(was) = self.shots.last() {
            self.changes.push(Change::new(was, &s, self.tile()));
        }
        self.shots.push(s);
        self.doing.push(l.p.doing());
        self.heads.push(l.p.where_is(BROW));
        if self.shots.len() > 5 {
            self.shots.remove(0);
            self.doing.remove(0);
            self.changes.remove(0);
            self.heads.remove(0);
        }
        // The last picture tells whether it stands still again: it is the one before that is looked at. (What has just been pressed answers at
        // once: so people know that it has been felt.)
        let n = self.shots.len();
        if n < 4 || self.t - FRAME - self.touched < ANSWERS {
            return;
        }
        let (mut much, mut part) = self.jumped(n - 2);
        let mut what = format!("{much:.1} tiles");
        let low = part[1] as f32 >= l.p.spot.y - TILE * self.scale && part[3] - part[1] <= 2 * self.tile();
        let far: [f32; 3] = std::array::from_fn(|k| self.heads[n - 3 + k].distance(self.heads[n - 4 + k]) / self.scale);
        // (Behind something, or far away, nobody sees where it is. Its down is as good as white.)
        let seen = |k: usize| self.shots[k].at(self.heads[k].x as i32, self.heads[k].y as i32).iter().all(|c| *c > 200);
        if far[1] > JERK && far[2] < RESTS && far[1] > 3.0 * far[0] && seen(n - 3) && seen(n - 2) {
            let at = self.heads[n - 2].as_ivec2();
            (much, part, what) = (far[1], [at.x - 60, at.y - 60, at.x + 60, at.y + 60], format!("its head goes {:.1} pixels, after {:.1} and before {:.1}", far[1], far[0], far[2]));
        }
        if much > if low { DUST } else { LARGE } {
            let j = Jump { t: self.t - FRAME, doing: [self.doing[n - 3], self.doing[n - 2]], much, what, part };
            if let Some(f) = &self.folder {
                let name: String = self.film.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                std::fs::create_dir_all(f).unwrap();
                std::fs::write(format!("{f}/{name}-{:.2}.png", j.t), side_by_side(&self.shots, part)).unwrap();
            }
            self.jumps.push(j);
        }
    }
    /// How much has jumped in picture `n` of those at hand, and where.
    fn jumped(&self, n: usize) -> (f32, [i32; 4]) {
        let (tile, step) = (self.tile(), (STEP * self.scale).round() as i32);
        let now = &self.changes[n - 1];
        // What was measured of the tiles around, in the picture before and in the one after.
        let mut known: [HashMap<(i32, i32), f32>; 2] = Default::default();
        let (mut much, mut part) = (0.0, [i32::MAX, i32::MAX, i32::MIN, i32::MIN]);
        for (i, bare) in now.by.iter().enumerate().filter(|b| *b.1 >= SEEN) {
            let (x, y) = (now.left + i as i32 % now.w, now.top + i as i32 / now.w);
            // (Something that is on its way goes now two pixels, now three. Most tiles need no closer look.)
            if [n - 1, n + 1].iter().any(|m| self.changes[m - 1].of(x, y) > 0.6 * bare) {
                continue;
            }
            let by = moved(&self.shots[n - 1], &self.shots[n], x, y, tile, step);
            if by < SEEN {
                continue;
            }
            let mut still = |k: usize, m: usize| {
                (-NEAR..=NEAR).flat_map(|dy| (-NEAR..=NEAR).map(move |dx| (x + dx, y + dy))).all(|(x, y)| {
                    self.changes[m - 1].of(x, y) <= STILL * by
                        || *known[k].entry((x, y)).or_insert_with(|| moved(&self.shots[m - 1], &self.shots[m], x, y, tile, step)) <= STILL * by
                })
            };
            if still(0, n - 1) && still(1, n + 1) {
                much += by;
                part = [part[0].min(x * tile), part[1].min(y * tile), part[2].max((x + 1) * tile), part[3].max((y + 1) * tile)];
            }
        }
        (much, part)
    }
}

/// This piece of the screen in a few pictures, as a PNG file.
fn side_by_side(shots: &[Shot], [left, top, right, bottom]: [i32; 4]) -> Vec<u8> {
    let (w, h) = ((right - left + 80) as usize, (bottom - top + 80) as usize);
    let mut c = Canvas::new((w + 4) * shots.len(), h);
    let wide = c.w;
    for (k, s) in shots.iter().enumerate() {
        for i in 0..w * h {
            let p = s.at(left - 40 + (i % w) as i32, top - 40 + (i / w) as i32);
            let desk = |c: usize| p[c] as u32 + [180, 190, 200][c] * (255 - p[3] as u32) / 255;
            c.px[i / w * wide + k * (w + 4) + i % w] = [desk(0) as u8, desk(1) as u8, desk(2) as u8, 255];
        }
    }
    png::write(&c)
}

/// Three in the afternoon; the duck stands there, on a screen with this scale, so far from its left edge (1: at the right one), and has
/// come to rest.
fn begin(l: &mut Life, scale: f32, x: f32) {
    l.again(at(0, 15, 0), None);
    l.p.areas = vec![Area { x: 0.0, y: 0.0, w: DESK.w * scale, h: DESK.h * scale, scale }];
    (l.p.spot.x, l.p.spot.y) = (x * DESK.w * scale, 900.0 * scale);
    l.p.world = there(30.0);
    l.p.come_home();
    l.p.home = l.p.spot;
    l.p.settings.talk = false;
    l.go(4.0);
    l.p.settings.talk = true;
    play(l, "idle", "");
    l.go(0.25);
}
fn play(l: &mut Life, name: &str, with: &str) {
    l.p.play(acts::by_name(name, with).unwrap_or_else(|| panic!("there is no {name} {with}")), 0.3);
}

/// It walks to its pond, is away, comes home three seconds later and gives what it has brought. That is as far as `on` lets it get; it is
/// told what the duck does, before every step.
fn trip(l: &mut Life, mut on: impl FnMut(&mut Life) -> bool) {
    l.p.mood.set(0.0);
    l.p.memory.trips = 2;
    play(l, "leave", "");
    let mut away = 0;
    while on(l) {
        if l.p.doing() == "away" {
            away += 1;
            assert!(away < 600, "it does not come home");
            if away == 180 {
                let now = l.now.unix;
                l.p.memory.trip = Some(Trip { from: now - 3600.0, until: now, total: 3600.0, ..Trip::default() });
            }
        }
        l.step(FRAME);
    }
}

/// Three acts draw the pond one after the other: it goes there and hangs up its letter, it is away, it comes out again. Where one of them
/// takes over from another, nothing of what stands there may stir, wherever on the screen that is, for each of them thinks of another
/// place as the middle: of the spot where the duck stands, or of the reeds.
#[test]
fn the_pond_stays_where_it_is() {
    let places: Vec<(f32, f32)> = [1.0, 2.0].into_iter().flat_map(|scale| [0.0, 0.3, 0.7, 1.0].map(|x| (scale, x))).collect();
    let bad = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for (scale, x) in places {
            let bad = &bad;
            s.spawn(move || {
                let mut l = Life::new(at(0, 15, 0));
                begin(&mut l, scale, x);
                // When does the next one take over? (Counted in steps.)
                let (mut n, mut turns) = (0, vec![]);
                trip(&mut l, |l| {
                    n += 1;
                    if ["away", "back"].get(turns.len()) == Some(&l.p.doing()) {
                        turns.push(n);
                    }
                    turns.len() < 2
                });
                // Once more, and now we look: at the last two pictures of one act and the first two of the next.
                begin(&mut l, scale, x);
                let (mut n, mut shots) = (0, vec![]);
                trip(&mut l, |l| {
                    n += 1;
                    if turns.iter().any(|t| (t - 2..t + 2).contains(&n)) {
                        shots.push(Shot::take(l));
                    }
                    n < turns[1] + 2
                });
                for (which, shots) in ["it is away from now on", "it is on its way home from now on"].into_iter().zip(shots.chunks(4)) {
                    for k in 1..4 {
                        let c = Change::new(&shots[k - 1], &shots[k], (TILE * scale) as i32);
                        let most = c.by.iter().copied().fold(0.0, f32::max);
                        println!("scale {scale}, {x}: {which}, picture {k}: {most:.4}, {:.3} in all", c.by.iter().sum::<f32>());
                        if most > STIRS {
                            bad.lock().unwrap().push(format!("scale {scale}, {x} of the screen from the left: {which}, and in picture {k} of these a tile has changed by {most:.2}"));
                        }
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "the pond stirs: {bad:#?}");
}

type Film = (String, Box<dyn Fn(&mut Life, &mut Eye) + Send + Sync>);

/// How long it takes until it only stands there again; no longer than `most`. `beside`: the pointer rests there all the time (duck units
/// from the spot under its feet, to the right and up).
fn length(l: &mut Life, name: &str, with: &str, most: f64, beside: Option<Vec2>) -> f64 {
    begin(l, 1.0, 0.625);
    play(l, name, with);
    rest(l, beside);
    let mut t = 0.0;
    while t < most && l.p.doing() != "idle" {
        l.step(FRAME);
        t += FRAME;
    }
    t
}
fn rest(l: &mut Life, beside: Option<Vec2>) {
    if let Some(at) = beside {
        let at = l.p.spot + Vec2::new(at.x, -at.y) * l.p.unit();
        l.p.pointer(Pointer::Move(at));
    }
}
/// One act to its end, at most so many seconds of it, and a little of what comes then.
fn whole(name: &str, with: &str, most: f64) -> Film {
    let (n, w) = (name.to_string(), with.to_string());
    (format!("{name} {with}").trim().into(), Box::new(move |l, e| {
        play(l, &n, &w);
        let act = l.p.doing();
        if ["kicks", "morning day", "groggy night"].contains(&w.as_str()) {
            // These begin in the middle of its sleep. Nothing but the studio brings it there, and one sees that.
            e.skip(l, 0.5);
        }
        let mut idle = 0;
        while e.t < most && idle < 60 {
            e.step(l);
            idle += (l.p.doing() == "idle" && act != "idle") as usize;
        }
    }))
}
/// To its pond and back again: what one sees until it has been away for a second, or the rest of it.
fn there_and_back(x: f32, home: bool) -> Film {
    (format!("trip at {x}, {}", if home { "home" } else { "out" }), Box::new(move |l, e| {
        begin(l, 1.0, x);
        let (mut away, mut rests) = (0, 0);
        trip(l, |l| {
            away += (l.p.doing() == "away") as usize;
            rests += (l.p.doing() == "idle") as usize;
            if home == (away >= 60) {
                e.look(l);
            }
            e.t += FRAME;
            if home { rests < 60 } else { away < 60 }
        });
    }))
}
/// After so many seconds of it people choose something else from the menu: what it had with it is put away, and not just gone, and the
/// duck gets out of whatever it was in the middle of.
fn cut_short(name: &str, with: &str, after: f64, by: u32) -> Film {
    let (n, w) = (name.to_string(), with.to_string());
    (format!("{} is cut short after {after}", format!("{name} {with}").trim()), Box::new(move |l, e| {
        play(l, &n, &w);
        e.skip(l, after - 0.1);
        e.go(l, 0.1);
        l.p.command(by);
        e.go(l, 1.6);
    }))
}
/// So many seconds after an act has begun, a press on its belly; and that goes up from there, if it is to be lifted.
fn pressed(name: &str, with: &str, after: f64, lifts: bool) -> Film {
    let (n, w) = (name.to_string(), with.to_string());
    (format!("{} {} after {after}", format!("{name} {with}").trim(), if lifts { "is lifted" } else { "is pressed" }), Box::new(move |l, e| {
        play(l, &n, &w);
        e.skip(l, after - 0.1);
        e.go(l, 0.1);
        let (u, mut at) = (l.p.unit(), l.belly());
        l.p.pointer(Pointer::Down(at));
        for _ in 0..if lifts { 18 } else { 5 } {
            if lifts {
                at += Vec2::new(0.05, -0.12) * u;
                l.p.pointer(Pointer::Move(at));
            }
            e.step(l);
        }
        l.p.pointer(Pointer::Up(at));
        e.go(l, 3.5);
    }))
}
/// Kept up with a short tap now and then, and missed in the end.
fn kept_up(taps: u32) -> Film {
    (format!("keepy with {taps} taps"), Box::new(move |l, e| {
        play(l, "keepy", "");
        for k in 0..taps {
            e.go(l, 0.9);
            l.p.frame();
            let at = l.p.where_is(Vec3::new(0.0, 0.75, 0.6)) + Vec2::X * (k % 3) as f32 * 20.0;
            l.p.pointer(Pointer::Down(at));
            e.touched = e.t;
            e.go(l, 0.07);
            l.p.pointer(Pointer::Up(at));
            e.touched = e.t;
        }
        e.go(l, 5.0);
    }))
}
/// The last seconds of one that begins like another one.
fn end(name: &str, with: &str, last: f64, beside: Option<Vec2>) -> Film {
    let (n, w) = (name.to_string(), with.to_string());
    (format!("the end of {name} {with}{}", if beside.is_some() { " with the pointer beside it" } else { "" }), Box::new(move |l, e| {
        let all = length(l, &n, &w, 90.0, beside);
        begin(l, 1.0, 0.625);
        play(l, &n, &w);
        rest(l, beside);
        e.skip(l, (all - last).max(0.0));
        e.go(l, last + 1.0);
    }))
}

/// The pointer holds its food there (see `length`): it goes there and eats. `gives`: it is put down there with a press.
fn fed(food: usize, at: Vec2, gives: bool) -> Film {
    (format!("food {food} {} at {}, {}", if gives { "is put down" } else { "is held" }, at.x, at.y), Box::new(move |l, e| {
        l.p.command(id::EAT + food as u32);
        e.go(l, 0.1);
        rest(l, Some(at));
        if gives {
            e.go(l, 1.5);
            let there = l.p.spot + Vec2::new(at.x, -at.y) * l.p.unit();
            l.p.pointer(Pointer::Down(there));
            e.touched = e.t;
            e.go(l, 0.1);
            l.p.pointer(Pointer::Up(there));
        }
        e.go(l, 7.0);
    }))
}
/// It is away, and people do one thing after the other from the menu: first which, and how long before the next.
fn meanwhile(all: &'static [(u32, f64)]) -> Film {
    ("it is away, and they do this and that".into(), Box::new(move |l, e| {
        l.p.mood.set(5.0);
        let now = l.now.unix;
        l.p.memory.trip = Some(Trip { from: now - 600.0, until: now + 3000.0, total: 3600.0, ..Trip::default() });
        play(l, "away", "");
        e.skip(l, 2.0);
        for (what, secs) in all {
            l.p.command(*what);
            e.go(l, *secs);
        }
    }))
}
/// They skip once, and so long after that press they choose something else from the menu.
fn cut_after_a_hop(after: f64, by: u32) -> Film {
    (format!("rope is cut short {after} after a hop"), Box::new(move |l, e| {
        play(l, "rope", "");
        e.skip(l, 5.0);
        let at = l.belly();
        l.p.pointer(Pointer::Down(at));
        l.p.pointer(Pointer::Up(at));
        e.touched = e.t;
        e.go(l, after);
        l.p.command(by);
        e.go(l, 1.6);
    }))
}

/// Somebody who takes part in what they do together. (Most slips only come then, and so does all that is their turn.)
#[derive(Default)]
struct Hand {
    /// So many pictures they have been waiting for the right moment, and so many more they hold what they have pressed.
    waits: usize,
    holds: usize,
    at: Vec2,
    /// So often they have found it.
    found: usize,
}

/// The mouth they draw on its belly, from one corner to the other, and in how many pictures.
const SMILE: fn(f32) -> Vec2 = |k| Vec2::new(0.60 * k - 0.30, 0.37 + 0.15 * (2.0 * k - 1.0).powi(2));
const DRAWS: usize = 40;

impl Hand {
    /// Before every picture: what they do so many seconds after it has begun. True: they have just pressed something, or let go of it.
    fn plays(&mut self, l: &mut Life, name: &str, with: &str, t: f64) -> bool {
        let on = |l: &Life, at: Vec2| l.p.spot + Vec2::new(at.x, -at.y) * l.p.unit();
        let (pose, strip) = (l.p.pose(), l.p.written()[0]);
        let small = pose.size < 0.5;
        if name == "hide" && (self.found == 0 && small || self.found == 1 && !small && pose.size > 0.9) {
            self.found += 1;
        }
        // Is it the moment? And when it has been that for so many pictures: a press there on the stage, that lasts so many pictures.
        let (now, after, at, holds) = match name {
            "gym" => (t > 3.7, 56, Vec2::new(0.25, 0.80), 26),
            "read" => (t > 2.4, 44, Vec2::new(0.36, 0.22), 4),
            "hide" if self.found == 0 => (pose.head.x < -0.2, 24, Vec2::new(0.0, 0.8), 2),
            "hide" if self.found == 1 => (small, 54, Vec2::new(0.0, 0.3), 2),
            "work" if strip == "批准我" => (true, 84, Vec2::new(0.05, 1.40), 2),
            "work" => (!strip.is_empty(), 24, Vec2::new(0.10, 0.62), 2),
            "belly" => (self.found == 0 && t > 3.0, 10, SMILE(0.0), DRAWS),
            _ => (false, 0, Vec2::ZERO, 0),
        };
        if self.holds > 0 {
            self.holds -= 1;
            if name == "belly" {
                self.at = on(l, SMILE(1.0 - self.holds as f32 / DRAWS as f32));
                l.p.pointer(Pointer::Move(self.at));
            }
            if self.holds == 0 {
                l.p.pointer(Pointer::Up(self.at));
            }
            return self.holds == 0;
        }
        self.waits = if now { self.waits + 1 } else { 0 };
        // (Pages are there to be turned as long as the book takes the wheel. So little of that turns none.)
        let shut = |l: &mut Life| name == "read" && !l.p.pointer(Pointer::Wheel(on(l, Vec2::splat(0.3)), -0.01));
        if self.waits > after && !shut(l) {
            // (People press what they see.)
            l.p.frame();
            (self.waits, self.holds, self.at) = (0, holds, on(l, at));
            l.p.pointer(Pointer::Down(self.at));
            self.found += (name == "belly") as usize;
            return true;
        }
        // Without pressing anything they rub its chin, its cheek and the top of its head; and when it seeks them they are beside it, on it, or
        // far away.
        let to = match name {
            "bath" if t > 2.0 => {
                let place = [Vec2::new(0.0, 0.95), Vec2::new(0.66, 1.15), Vec2::new(0.0, 1.72)][(t / 3.5) as usize % 3];
                on(l, place + Vec2::new(0.40 * (t * 12.6).sin() as f32, 0.06 * (t * 5.0).sin() as f32))
            }
            "hide" if self.found == 2 && with.starts_with("leak") => on(l, Vec2::new(0.15, 0.9)),
            "hide" if self.found == 2 && with.starts_with("peek") => Vec2::splat(30.0),
            "hide" if self.found == 2 && self.waits < 1 => {
                self.waits = 1;
                on(l, Vec2::new(if with.starts_with("walk") { -1.75 } else { 1.75 }, 1.0))
            }
            _ => return false,
        };
        l.p.pointer(Pointer::Move(to));
        false
    }
}
/// What they do together, with a slip in the middle, and somebody takes part. (How it begins others have shown.)
fn joined(name: &str, with: String) -> Film {
    let n = name.to_string();
    (format!("do {n},{with} with a hand"), Box::new(move |l, e| {
        play(l, "do", &format!("{n},{with}"));
        e.skip(l, 1.5);
        let (mut hand, mut idle) = (Hand::default(), 0);
        while e.t < 90.0 && idle < 60 {
            if hand.plays(l, &n, &with, e.t) {
                e.touched = e.t;
            }
            e.step(l);
            idle += (l.p.doing() == "idle") as usize;
        }
    }))
}

/// All that is played. Each group has a duck of its own: what that does by chance depends on what it has done before. The longest ones
/// come first, so that nobody has to wait for them in the end.
fn films() -> Vec<Vec<Film>> {
    let of = |name: &str, with: &[&str], most: f64| -> Vec<Film> { with.iter().map(|w| whole(name, w, most)).collect() };
    let mut all: Vec<Vec<Film>> = vec![];
    all.extend([(0.3, false), (0.3, true), (0.7, false), (0.7, true)].map(|(x, home)| vec![there_and_back(x, home)]));
    all.extend(["", "short", "kicks", "morning day", "groggy night"].map(|w| vec![whole("sleep", w, 45.0)]));
    all.extend([vec![whole("rope", "", 40.0)], vec![whole("rope", "alone", 40.0)], vec![whole("brood", "20", 35.0)]]);
    all.extend([vec![whole("catch", "", 25.0)], vec![whole("catch", "itself", 60.0)]]);
    all.extend(acts::big::all().map(|w| vec![whole("big", w, 30.0)]));
    all.push(of("gesture", acts::gesture::ALL, 12.0));
    all.push(of("habit", &["read:3", "strong:3", "grand:3", "eat:3", "hop:3", "soft:3", "soft:3:read"], 14.0));
    all.extend(["passing", "book", "photo"].map(|w| of("recall", &[w], 14.0)));
    // What the assistant of a page is at, one thing after the other; some of them only for a moment.
    all.push(vec![("aide".into(), Box::new(|l: &mut Life, e: &mut Eye| {
        for (state, secs) in [(1, 9.5), (2, 14.0), (3, 7.0), (4, 5.5), (5, 8.0), (2, 0.2), (1, 0.2), (5, 1.0), (7, 3.0), (2, 2.0), (8, 4.0), (5, 2.0), (6, 3.5)] {
            l.p.aide(state);
            e.go(l, secs);
        }
    }) as Box<_>)]);
    let names = acts::react::names();
    all.push(names.iter().map(|w| whole("react", w, 12.0)).collect());
    all.push(acts::meet::Hello::names().into_iter().map(|w| whole("hello", w, 20.0)).collect());
    all.push((0..food::NAMES.len()).map(|f| whole("feed", &f.to_string(), 20.0)).collect());
    all.push(of("rope", &["end:splat", "end:dumpling", "end:butt", "end:fly"], 12.0));
    all.push(of("rope", &["end:moustache", "end:thump", "end:toss", "end:hug"], 12.0));
    for d in DEEDS {
        for (k, e) in d.ends.iter().chain(d.rare).enumerate() {
            let with = format!("{},{e}", d.name);
            all.push(vec![if k == 0 { whole("do", &with, 90.0) } else { end("do", &with, 14.0, None) }]);
        }
        let small = [("alone", d.alone.is_some(), 40.0), ("along", d.along.is_some(), 30.0), ("next", d.next.is_some(), 12.0)];
        all.push(small.iter().filter(|s| s.1).map(|s| whole("do", &format!("{}/{}", d.name, s.0), s.2)).collect());
        all.push(acts::together::ways(d.name).map(|w| whole("balk", &format!("{w},{}", d.name), 6.0)).collect());
        let between: &[&str] = match d.name {
            "gym" => &["hang", "count", "tuft", "sit"],
            "read" => &["lay", "stuck", "doze"],
            "hide" => &["foot", "leak", "peek", "walk"],
            "work" => &["feet", "covers", "naps", "snatch"],
            "bath" => &["sinks", "splash", "spare"],
            "belly" => &["suck", "feet", "doze"],
            _ => &[],
        };
        for (w, e) in between.iter().zip(d.ends.iter().cycle().skip(1)) {
            all.push(vec![joined(d.name, format!("{w}+{e}"))]);
        }
    }
    all.push(["rope", "catch"].iter().flat_map(|g| ["peeks", "deaf", "deflates"].map(|w| whole("balk", &format!("{w},{g}"), 6.0))).collect());
    all.push(of("daily", &["stuck", "stuck,falls", "stuck,late", "backs", "backs,caught", "melts", "melts,flat", "melts,caught", "waits", "waits,caught", "so,0", "so,3", "huff", "dizzy,2.5", "dizzy,5", "dizzy,8", "dizzy,back"], 20.0));
    all.push(of("daily", &["chime,door", "chime,belly", "chime,forgets", "chime,springs,10,less", "chime,noon", "chime,six"], 9.0));
    all.push(vec![whole("sign", "0", 20.0), whole("sign", "0:1", 9.0), whole("sign", "0:2", 9.0), whole("sign", "0:3", 9.0), whole("sign", "turn:1", 9.0), whole("sign", "stow", 9.0), whole("sign", "report", 9.0)]);
    all.push(of("sign", &["snap", "score:0", "score:1", "score:2", "hold:0"], 9.0));
    all.push(vec![whole("walk", "2,0", 9.0), whole("walk", "-2,0,run", 9.0), whole("walk", "2,0,low", 9.0), whole("stroll", "", 20.0), whole("edge", "", 15.0), whole("edge", "left", 15.0), whole("follow", "", 10.0)]);
    all.push(vec![whole("brood", "", 15.0), whole("gloom", "", 15.0), whole("sit", "", 15.0)]);
    all.push(vec![whole("low", "low", 15.0), whole("low", "", 15.0), whole("wilt", "", 15.0)]);
    all.push(vec![whole("give", "", 30.0), whole("madeup", "", 30.0), whole("egg", "", 30.0), whole("tease", "", 12.0), whole("here", "", 12.0), whole("bye", "", 4.0)]);
    all.push(of("keepy", &["", "0,1", "1,9", "2,2", "3,3", "4,4"], 9.0));
    all.push(vec![kept_up(11)]);
    all.extend(acts::descend::NAMES.map(|n| vec![whole("descend", &format!("{n},5"), 15.0), cut_short("descend", &format!("{n},5"), 2.2, id::SIGN)]));
    all.push(of("keeps", &["you", "play", "peas", "fluff", "fluff:9", "made:20", "shell", "shell:2", "egg"], 20.0));
    // Whatever it has with it, somebody wants something else in the middle of that.
    let menu = [id::BED, id::SIGN, id::ROPE, id::EAT + 3, id::SIT];
    let big: Vec<&str> = acts::big::all().collect();
    all.extend(big.chunks(5).enumerate().map(|(k, some)| some.iter().zip(menu.iter().cycle().skip(k)).map(|(w, by)| cut_short("big", w, 6.0, *by)).collect()));
    let cut = |all: &[(&str, &str, f64, u32)]| -> Vec<Film> { all.iter().map(|&(name, with, after, by)| cut_short(name, with, after, by)).collect() };
    all.push(cut(&[("sleep", "asleep", 3.8, id::SIGN), ("sleep", "morning day", 5.5, id::SIGN), ("sleep", "", 9.0, id::ROPE), ("big", "cocoa", 13.0, id::SIGN), ("feed", "0", 2.7, id::BED)]));
    all.push(cut(&[("rope", "end:fly", 0.7, id::SIT), ("rope", "end:toss", 5.0, id::SIGN), ("rope", "end:hug", 1.6, id::BED), ("rope", "end:dumpling", 2.0, id::EAT), ("rope", "", 3.0, id::SIGN)]));
    all.push(cut(&[("low", "low", 8.0, id::SIGN), ("brood", "20", 5.0, id::SIGN), ("give", "", 3.0, id::ROPE), ("egg", "", 5.0, id::BED), ("leave", "", 4.0, id::SIGN)]));
    for d in DEEDS {
        let with = format!("{},{}", d.name, d.ends[0]);
        all.push(cut(&[("do", &with, 9.0, id::BED), ("do", &with, 16.0, id::SIGN)]));
        for (k, e) in d.ends.iter().enumerate() {
            let with = format!("{},{e}", d.name);
            let films: Vec<Film> = [1.0, 2.0, 4.0, 6.0, 12.0, 14.0, 18.0, 22.0, 26.0, 28.0, 30.0, 32.0, 34.0, 36.0].iter().skip(k % 2).step_by(2).zip(menu.iter().cycle().skip(k)).map(|(after, by)| cut_short("do", &with, *after, *by)).collect();
            all.push(films);
        }
    }
    // What came with its growing up: its accounts, its notebook, what it has learnt at school, and what is done about its small complaints.
    all.push(of("account", &["", "count"], 12.0));
    all.extend([vec![whole("notebook", "", 40.0)], vec![whole("notebook", "album", 40.0)], vec![whole("notebook", "sits", 40.0)]]);
    all.push(of("skill", &["signs", "pea", "teaches", "muscle", "curl", "glasses"], 12.0));
    all.push(of("care", &["come1", "1", "1,sneeze", "back"], 25.0));
    all.push(of("care", &["come2", "2", "come3", "3"], 25.0));
    // Its door plate and the book of its guests; who comes to see it; its slips; and a call from a program.
    all.extend(["", "over", "open", "new"].map(|w| vec![whole("plate", w, 45.0)]));
    all.push(of("guests", &[""], 45.0));
    all.extend(["mirror", "back:lanky", "corn:fluff", "peek+corn", "inside:cat", "corn:robot", ":box3"].map(|w| vec![whole("visit", w, 60.0)]));
    all.push(of("post", &["sends", "reply", "eats", "home", "not", "no"], 20.0));
    all.push(of("claw", &["on", "task_done:1", "task_failed:1", "need_you:1", "refused:1", "bow:1", "hop:1"], 14.0));
    all.push(vec![pressed("rope", "", 1.2, false), pressed("gloom", "", 8.3, true)]);
    all.push([0.05, 0.10, 0.15, 0.20].map(|t| cut_after_a_hop(t, id::EAT + 1)).into());
    // With its head in the water; and on its way to bed.
    all.push(cut(&[("big", "fish", 2.1, id::EAT + 1), ("big", "fish", 4.7, id::SIGN), ("sleep", "", 2.4, id::EAT + 1), ("sleep", "", 7.0, id::SIGN)]));
    // Woken from the menu, with a bubble at its nose.
    all.push(cut(&[("sleep", "asleep", 14.0, id::UP)]));
    // The food is where people hold it: beside it, far away, high up.
    for food in 0..food::NAMES.len() {
        let places = [Vec2::new(-1.8, 1.4), Vec2::new(-2.6, 0.7), Vec2::new(2.8, 1.6)];
        all.push(places.into_iter().map(|at| fed(food, at, false)).chain([fed(food, places[food % 3], true)]).collect());
    }
    // The small cross is there all the time.
    let beside = Some(Vec2::new(1.6, 0.9));
    all.extend(DEEDS.iter().filter(|d| d.name == "read").flat_map(|d| d.ends.iter().chain(d.rare).map(|e| vec![end("do", &format!("read,{e}"), 9.0, beside)])));
    // Their pointer lies on its belly, and has the crayon with it, and they draw nothing.
    all.push(vec![end("do", "belly,hush", 34.0, Some(Vec2::new(-0.34, 0.33)))]);
    all.push(vec![meanwhile(&[(id::SNACK, 2.0), (id::LAMP, 2.0), (id::WRITE + 1, 6.0), (id::CALL, 4.0), (id::WRITE + 3, 1.5), (id::CALL, 1.4), (id::CALL, 1.8), (id::CALL, 1.2), (id::CALL, 2.0), (id::WRITE + 2, 1.0), (id::WRITE, 3.0)])]);
    // The last night of the year, and the first one of the next.
    // (Torn off too early, the page is there again in a moment.)
    all.push([("peek", "", at(-18, 23, 50)), ("midnight", "", at(-17, 0, 1)), ("midnight", "late", at(-17, 0, 1)), ("midnight", "", at(-18, 23, 0))].into_iter().map(|(name, with, now)| {
        let (film, play): Film = whole(name, with, 20.0);
        let on_that_day: Film = (film, Box::new(move |l, e| {
            // (It was hatched long before that, or there is no page of the old year.)
            (l.now, l.p.memory.born) = (now, now.unix - 1e6);
            l.p.world = there(3.0);
            l.go(3.0);
            play(l, e);
        }));
        on_that_day
    }).collect());
    all
}

/// Nothing jumps, in no scene and not where one follows on another.
#[test]
fn nothing_jumps() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let wanted = |film: &str| film.contains(&only);
    let mut groups = films();
    groups.iter_mut().for_each(|g| g.retain(|f| !LATER.iter().any(|l| f.0.contains(l))));
    groups.retain(|g| g.iter().any(|f| wanted(&f.0)));
    let (next, bad, times) = (AtomicUsize::new(0), Mutex::new(vec![]), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
                while let Some(group) = groups.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut l = Life::new(at(0, 15, 0));
                    for (film, play) in group {
                        let from = std::time::Instant::now();
                        begin(&mut l, 1.0, 0.625);
                        let mut e = Eye::new(&l, film);
                        // (It is played in any case: what the next one does by chance depends on that.)
                        e.open = wanted(film);
                        play(&mut l, &mut e);
                        times.lock().unwrap().push((from.elapsed().as_secs_f64(), e.t, film.clone()));
                        for j in e.jumps {
                            if FINE.iter().any(|f| film.starts_with(f.0) && (f.1..f.2).contains(&j.t)) {
                                continue;
                            }
                            let [left, top, right, bottom] = j.part;
                            bad.lock().unwrap().push((j.much, format!("{film}, after {:.2} s ({} > {}): {} at {left},{top}, {} x {}", j.t, j.doing[0], j.doing[1], j.what, right - left, bottom - top)));
                        }
                    }
                }
            });
        }
    });
    let mut times = times.into_inner().unwrap();
    times.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} films, {:.0} s of them, {:.0} s of work; most of it: {:.1?}", times.len(), times.iter().map(|t| t.1).sum::<f64>(), times.iter().map(|t| t.0).sum::<f64>(), &times[..times.len().min(8)]);
    let mut bad = bad.into_inner().unwrap();
    bad.sort_by(|a, b| b.0.total_cmp(&a.0));
    let bad: Vec<String> = bad.into_iter().map(|b| b.1).collect();
    assert!(bad.is_empty(), "{} times something has jumped. (How to see that: at the top of this file.) {bad:#?}", bad.len());
}

/// Whoever makes a new act has it looked at, too: it has to be in `films`.
#[test]
fn every_act_is_looked_at() {
    // Every film ends with the first one; the others are only for the studio.
    let left_out = ["idle", "show", "fit"];
    let text = include_str!("../src/acts/mod.rs");
    let text = text.split_once("pub fn by_name").unwrap().1.split_once("_ => return None").unwrap().0;
    let mut names: Vec<&str> = text.lines().filter_map(|l| l.trim().strip_prefix('"')?.split_once('"').map(|n| n.0)).collect();
    names.dedup();
    assert!(names.len() > 30, "{names:?}");
    let films: Vec<String> = films().into_iter().flatten().map(|f| f.0.replace("trip", "leave away back")).collect();
    let missing: Vec<&str> = names.into_iter().filter(|n| !left_out.contains(n) && !films.iter().any(|f| f.split(' ').any(|w| w == *n))).collect();
    assert!(missing.is_empty(), "nobody looks at {missing:?}");
}
