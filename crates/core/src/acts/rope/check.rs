//! Looks at the rope in the pictures of a game, as it is drawn there. Whatever happens, it goes round the duck and not through it,
//! and it bends like a rope and not like wire.
use super::rules::lead;
use super::*;
use crate::look;
use crate::pet::{Area, Pet, Pointer};
use crate::props::rope::{spine, THICK};
use crate::rig::{Hook, Part};
use crate::util::Now;
use std::cell::RefCell;
use std::rc::Rc;

/// The rope in one picture.
struct Seen {
    /// Seconds in this scene, and which it is; seconds since the rope was caught by the ankles of the duck, if it was.
    t: f32,
    scene: Scene,
    rest: Option<f32>,
    line: Line,
    /// Where one sees it go into the duck.
    cuts: Vec<Vec3>,
    /// How far it turns within twice its own width where it turns most (radians), and where.
    fold: (f32, Vec3),
    /// Its ends, seen from the beak.
    ends: [Vec3; 2],
    /// Both eyes and the top of its head in the picture (pixels), and how near the rope comes to an eye there (units).
    eyes: [Vec2; 2],
    top: Vec2,
    near: f32,
    /// How much of it one sees (units of its length).
    shown: f32,
    /// How far along it the spots of its middle are, and whether each of them is seen in front of the duck (1), is behind it (-1)
    /// or neither.
    spots: Vec<(f32, i8)>,
    /// How far the lowest spot of its feet is above the top of its head (below zero: it is not).
    feet: f32,
    /// How much of it lies behind one of its feet (units of its length).
    trodden: f32,
}
/// As long as a grip, and a little more.
const GRIP: f32 = 0.25;
const PARTS: [Part; 5] = [Part::Skin, Part::WingL, Part::WingR, Part::FootL, Part::FootR];

impl Seen {
    fn of(r: &Rope, rig: &Rig, cam: &Cam) -> Self {
        let line = r.drawn.get();
        let all = spine(&line);
        let eyes = [-1.0, 1.0].map(|m| {
            let rest = rig.flesh(Part::Skin).pos.iter().zip(rig.now(Part::Skin, cam)).filter(|(p, _)| p.z > 0.0);
            let far = |p: &Vec3| Vec2::new(p.x, p.y).distance_squared(Vec2::new(m * look::EYE[0], look::EYE[1]));
            cam.at(rest.min_by(|a, b| far(a.0).total_cmp(&far(b.0))).unwrap().1)
        });
        let near = all.iter().flat_map(|p| eyes.map(|e| e.distance(cam.at(*p)))).fold(f32::MAX, f32::min) / cam.unit;
        let beak = rig.hook(Hook::Beak).inverse();
        let ends = [line[0], line[rope::N - 1]].map(|p| beak.transform_point3(p));
        let top = cam.at(rig.hook(Hook::Crown).translation.into());
        // (When it skips by itself it has both grips in its wings.)
        let (far, depth) = (lengths(&all), depths(rig, cam, &all, &PARTS));
        let on = depths(rig, cam, &all, &PARTS[3..]);
        let trodden = far.windows(2).zip(on.windows(2)).filter(|(_, d)| d.iter().all(|d| d.1 > d.0)).map(|(s, _)| s[1] - s[0]).sum();
        let held = if r.game { 0.0 } else { GRIP };
        let [from, to] = [held, far[far.len() - 1] - held].map(|x| far.partition_point(|s| *s < x));
        let free = from.min(to)..to;
        let cuts = cuts(&all[free.clone()], &depth[free]);
        let side = |d: &(f32, f32)| if d.1 == f32::MIN { 0 } else if d.0 > d.1 { 1 } else { -1 };
        let spots: Vec<(f32, i8)> = far.iter().zip(&depth).map(|(s, d)| (*s, side(d))).collect();
        let shown = spots.windows(2).filter(|w| w[0].1.min(w[1].1) >= 0).map(|w| w[1].0 - w[0].0).sum();
        let feet = rig.now(Part::FootL, cam).chain(rig.now(Part::FootR, cam)).map(|p| p.y).fold(f32::MAX, f32::min);
        let feet = feet - rig.now(Part::Skin, cam).map(|p| p.y).fold(0.0, f32::max);
        Seen { t: r.t, scene: r.scene, rest: r.rest.map(|q| r.t - q.1), line, cuts, fold: folds(&all, 2.0 * THICK), ends, eyes, top, near, shown, spots, feet, trodden }
    }
    fn bends(&self, what: &str, most: f32) {
        let (turn, at) = self.fold;
        assert!(turn < most, "{what}, {:.2} s into {:?}: the rope turns by {turn:.1} at {at:.2}", self.t, self.scene);
    }
    /// The longest piece of it from one of its points to the next.
    fn piece(&self) -> f32 {
        self.line.windows(2).map(|w| w[0].distance(w[1])).fold(0.0, f32::max)
    }
}

/// How near each of these spots is to us, and what of these parts of the duck is seen in the same place of the picture (`f32::MIN`: nothing).
fn depths(rig: &Rig, cam: &Cam, spots: &[Vec3], parts: &[Part]) -> Vec<(f32, f32)> {
    let mut order: Vec<(usize, [f32; 4], f32)> = spots.iter().enumerate().map(|(i, p)| (i, cam.see(*p), f32::MIN)).collect();
    order.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    for &part in parts {
        let at: Vec<[f32; 4]> = rig.now(part, cam).map(|p| cam.see(p)).collect();
        for t in rig.flesh(part).idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| at[i as usize]);
            let e = |a: [f32; 4], b: [f32; 4], p: [f32; 4]| (b[0] - a[0]) * (p[1] - a[1]) - (p[0] - a[0]) * (b[1] - a[1]);
            let area = e(a, b, c);
            if area.abs() < 1e-9 {
                continue;
            }
            let from = order.partition_point(|s| s.1[0] < a[0].min(b[0]).min(c[0]));
            for (_, p, front) in order[from..].iter_mut().take_while(|s| s.1[0] <= a[0].max(b[0]).max(c[0])) {
                let w = [e(b, c, *p), e(c, a, *p), e(a, b, *p)].map(|w| w / area);
                if w.iter().all(|w| *w >= 0.0) {
                    *front = front.max(w[0] * a[2] + w[1] * b[2] + w[2] * c[2]);
                }
            }
        }
    }
    order.sort_by_key(|s| s.0);
    order.into_iter().map(|s| (s.1[2], s.2)).collect()
}

/// Where one sees a line of spots go into the duck: here it is in front of it, and a little further on it is all behind the same
/// smooth surface. Behind the edge of a wing or of its head it may go; and what lies on the ground lies under its feet.
fn cuts(spots: &[Vec3], depth: &[(f32, f32)]) -> Vec<Vec3> {
    let ahead = |i: usize| depth[i].0 - depth[i].1;
    let same = |i: usize, j: usize| depth[i].1 > f32::MIN && (depth[i].1 - depth[j].1).abs() < 0.10;
    let gone = |mut i: usize, on: isize| loop {
        let next = i.wrapping_add_signed(on);
        if ahead(i) < -THICK {
            return true;
        } else if next >= spots.len() || !same(i, next) || ahead(next) > 0.0 {
            return false;
        }
        i = next;
    };
    let goes_in = |i: usize, j: usize| {
        let on = j as isize - i as isize;
        spots[i].y > 2.5 * THICK && same(i, j) && ahead(i) > 0.0 && ahead(j) <= 0.0 && gone(j, on)
    };
    (1..spots.len()).filter(|i| goes_in(i - 1, *i) || goes_in(*i, i - 1)).map(|i| spots[i]).collect()
}

/// How far each of these spots is from the first one, along the line.
fn lengths(all: &[Vec3]) -> Vec<f32> {
    let on = |(s, was): &mut (f32, Vec3), p: &Vec3| {
        *s += p.distance(*was);
        *was = *p;
        Some(*s)
    };
    all.iter().scan((0.0, all[0]), on).collect()
}

/// How far a line of spots turns within so much of it to either side, where it turns most. (Its grips are of wood.)
fn folds(all: &[Vec3], by: f32) -> (f32, Vec3) {
    let far = lengths(all);
    let at = |s: f32| {
        let i = far.partition_point(|f| *f < s).clamp(1, all.len() - 1);
        all[i - 1].lerp(all[i], ((s - far[i - 1]) / (far[i] - far[i - 1]).max(1e-6)).clamp(0.0, 1.0))
    };
    let steps = ((far[far.len() - 1] - 2.0 * GRIP) / (0.5 * THICK)).max(0.0) as usize;
    let turns = (0..steps).map(|k| {
        let s = GRIP + 0.5 * THICK * k as f32;
        let [a, b, c] = [s - by, s, s + by].map(at);
        ((b - a).angle_between(c - b), b)
    });
    turns.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default()
}

/// The pictures in which one sees the rope go into the duck, out of all that were looked at.
#[derive(Default)]
struct Breaks {
    looked: usize,
    at: Vec<String>,
}

impl Breaks {
    fn note(&mut self, what: &str, s: &Seen) {
        self.looked += 1;
        if let Some(c) = s.cuts.first() {
            self.at.push(format!("{what}, {:.2} s into {:?}, at {c:.2}", s.t, s.scene));
        }
    }
    fn at_most(&self, most: usize) {
        let (n, all, some) = (self.at.len(), self.looked, self.at.iter().step_by(1 + self.at.len() / 12));
        assert!(n <= most, "in {n} of {all} pictures the rope goes into the duck: {}", some.cloned().collect::<Vec<_>>().join("; "));
    }
}

/// The game, and somebody who looks at it.
struct Watched(Rc<RefCell<Rope>>, Rc<RefCell<Option<Seen>>>);

impl Act for Watched {
    fn name(&self) -> &'static str {
        "rope"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.0.borrow_mut().step(c)
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.0.borrow_mut().pack(dt)
    }
    fn firm(&self) -> bool {
        self.0.borrow().firm()
    }
    fn busy(&self) -> bool {
        self.0.borrow().busy()
    }
    fn room(&self) -> Room {
        self.0.borrow().room()
    }
    fn stage(&self) -> Option<Vec2> {
        self.0.borrow().stage()
    }
    fn tilt(&self) -> f32 {
        self.0.borrow().tilt()
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.0.borrow().wants(at, on)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let r = self.0.borrow();
        r.props(rig, cam);
        *self.1.borrow_mut() = (r.way != Way::None).then(|| Seen::of(&r, rig, cam));
    }
}

struct Show {
    pet: Pet,
    rope: Rc<RefCell<Rope>>,
    seen: Rc<RefCell<Option<Seen>>>,
    t: f64,
}

impl Show {
    fn new(seed: u64, rope: Rope) -> Self {
        let mut pet = Pet::new(seed, Self::clock(0.0));
        pet.areas = vec![Area { x: 0.0, y: 0.0, w: 900.0, h: 500.0, scale: 0.4 }];
        (pet.spot, pet.memory.born, pet.memory.lag) = (Vec2::new(450.0, 330.0), 1.7e9, 1.0);
        pet.begin();
        let (rope, seen) = (Rc::new(RefCell::new(rope)), Rc::default());
        pet.play(Box::new(Watched(Rc::clone(&rope), Rc::clone(&seen))), 0.0);
        Show { pet, rope, seen, t: 0.0 }
    }
    fn clock(t: f64) -> Now {
        Now { unix: 1.8e9, hour: 15, minute: 0, month: 6, day: 15, weekday: 1 }.later(t)
    }
    /// One picture further; nobody needs to look at it. False: it is over.
    fn goes_on(&mut self) -> bool {
        self.t += 1.0 / 60.0;
        self.pet.tick(1.0 / 60.0, Self::clock(self.t));
        self.pet.doing() == "rope"
    }
    /// The rope as it is drawn now, if it is there.
    fn look(&mut self) -> Option<Seen> {
        self.pet.frame();
        self.seen.take()
    }
    fn press(&mut self) {
        self.pet.pointer(Pointer::Key);
    }
}

/// Somebody who jumps every time, so much beside the best moment (-1: as early as counts, 1: as late), as long as it is told
/// when; None: not at all.
fn plays(mut off: impl FnMut(u32) -> Option<f64>) -> impl FnMut(&mut Show) {
    let (mut turn, mut late, mut pressed) = (u32::MAX, None, false);
    move |show| {
        let r = show.rope.borrow();
        let press = if r.scene == Scene::Play && r.rules.st() == St::Run {
            if r.rules.n != turn {
                (turn, pressed) = (r.rules.n, false);
                late = off(turn).map(|o| o * (lead(r.rules.base) + 8.0));
            }
            let now = late.is_some_and(|late| r.rules.hop().is_none() && r.now + 16.7 >= r.rules.pass_t - lead(r.rules.base) + late);
            now && !std::mem::replace(&mut pressed, now)
        } else {
            turn = u32::MAX;
            // The first one, and on after a stumble.
            let ready = r.scene == Scene::Play && r.rules.st() == St::Ready && r.t > 0.5 && r.rest.is_none_or(|q| r.t - q.1 > 1.6);
            ready && off(r.rules.n).is_some()
        };
        drop(r);
        if press {
            show.press();
        }
    }
}

const ENDS: [&str; 8] = ["splat", "dumpling", "butt", "fly", "moustache", "thump", "toss", "hug"];

/// Paper flies when the old best is beaten: in the very moment, while the rope goes on, and once, however many jumps come after it.
#[test]
fn a_record_is_a_party_once() {
    for (best, first) in [(12, vec![(13, 16)]), (400, vec![])] {
        let mut show = Show::new(3, Rope::new(true));
        show.pet.memory.rope_best = best;
        let (mut hand, mut had, mut thrown) = (plays(|_| Some(0.0)), 0, vec![]);
        while show.t < 40.0 && show.rope.borrow().rules.n < 24 && show.goes_on() {
            hand(&mut show);
            let r = show.rope.borrow();
            let now = r.stage.papers();
            if now > had {
                thrown.push((r.rules.n, now - had));
            }
            had = now;
        }
        assert_eq!(show.rope.borrow().rules.n, 24, "it tripped");
        assert_eq!(thrown, first, "the best was {best}");
    }
}

/// On sevens a chick quacks, and one can read that over its head. When somebody trips over that very jump the sign comes up there as
/// well, on the right: the word makes way for it at once, and covers nothing of what is written on it.
#[test]
fn a_quack_does_not_cover_the_sign() {
    let mut quacks = 0;
    for seed in 1..=8 {
        let mut show = Show::new(seed, Rope::new(true));
        let mut hand = plays(|n| (n < 6).then_some(0.0));
        while show.rope.borrow().rules.n < 4 {
            assert!(show.goes_on() && show.t < 8.0);
            hand(&mut show);
        }
        // (With a pause at an even number it is the turn of the one on the right.)
        show.pet.menu();
        (0..60).for_each(|_| assert!(show.goes_on()));
        show.pet.menu_closed();
        let (from, mut trips) = (show.t, false);
        while show.t < from + 9.0 && show.goes_on() {
            hand(&mut show);
            let r = show.rope.borrow();
            let (word, sign) = (r.stage.side() > 0.0, r.hud.signs());
            quacks += (word && sign == 0.0) as u32;
            trips |= r.rest.is_some_and(|q| q.2) && sign == 1.0;
            assert!(!word || sign < 0.34, "game {seed}, {:.2} s: {} is there, and {:.0} % of the sign", show.t, r.stage.word(), 100.0 * sign);
        }
        assert!(trips, "game {seed}: it did not trip, or no sign came");
    }
    assert!(quacks > 60, "{quacks} pictures with a quack on the right");
}

/// Caught by its ankles the rope stops there, goes slack and lies down on the ground before its feet. It is never seen across its
/// chest, nor do both halves of it end in its belly: be it the first jump or the seventh, leaning to the left or to the right,
/// too soon, too late or none at all.
#[test]
fn what_it_trips_over_lies_at_its_feet() {
    let mut breaks = Breaks::default();
    for n in [1, 2, 4, 7] {
        for (what, off) in [("too soon", Some(-1.6)), ("too late", Some(1.6)), ("not at all", None)] {
            let what = format!("jump {n} comes {what}");
            let mut show = Show::new(n as u64, Rope::new(true));
            let mut hand = plays(|k| if k < n { Some(0.0) } else { off.filter(|_| k == n) });
            let (mut ran, mut looked) = (false, 0);
            while show.t < 4.0 + 0.9 * n as f64 && show.goes_on() {
                hand(&mut show);
                ran |= show.rope.borrow().rules.st() == St::Run;
                // (It gets that far without a fault.)
                if show.rope.borrow().rules.n + 1 < n {
                    continue;
                }
                let Some(s) = show.look() else { continue };
                breaks.note(&what, &s);
                let Some(since) = s.rest.filter(|since| ran && s.scene == Scene::Play && *since < SLACK) else { continue };
                let high = s.line.iter().filter(|p| p.x.abs() < 0.5).map(|p| p.y).fold(0.0, f32::max);
                assert!(high < 0.15, "{what}, {since:.2} s after that: the rope is {high:.2} above the ground");
                looked += 1;
            }
            assert!(looked > 25, "{what}: it did not trip");
        }
    }
    breaks.at_most(0);
}

/// It gets its feet out of the rope that has caught them under its belly: that lies before them all the while.
#[test]
fn the_rope_it_trips_over_is_never_behind_a_foot() {
    let (mut bad, mut looked) = (vec![], 0);
    for n in [1, 2, 4, 7] {
        for off in [Some(1.6), None] {
            let mut show = Show::new(n as u64, Rope::new(true));
            let mut hand = plays(|k| if k < n { Some(0.0) } else { off.filter(|_| k == n) });
            let mut ran = false;
            while show.t < 4.0 + 0.9 * n as f64 && show.goes_on() {
                hand(&mut show);
                ran |= show.rope.borrow().rules.st() == St::Run;
                if show.rope.borrow().rules.n + 1 < n {
                    continue;
                }
                let Some(s) = show.look() else { continue };
                let Some(since) = s.rest.filter(|since| ran && s.scene == Scene::Play && *since < 0.7) else { continue };
                looked += 1;
                if s.trodden > THICK {
                    bad.push(format!("jump {n}, {off:?}, {since:.2} s after that: {:.2} of the rope", s.trodden));
                }
            }
        }
    }
    assert!(looked > 200 && bad.is_empty(), "{} of {looked} pictures {bad:#?}", bad.len());
}

/// All eight of them, from the first moment to the last wave of the chicks.
#[test]
fn it_goes_round_the_duck_however_a_round_ends() {
    let mut breaks = Breaks::default();
    for name in ENDS {
        let mut show = Show::new(1, Rope::ending(name).unwrap());
        let (e, mut left) = (End::by_name(name).unwrap(), 0);
        while show.goes_on() {
            // (While the count is there to be read, not much happens.)
            let quiet = (4.0..e.board() + 5.9).contains(&(show.t as f32));
            if quiet && (show.t * 60.0) as usize % 8 != 0 {
                continue;
            }
            let Some(s) = show.look() else { continue };
            left += (s.scene == Scene::Leave) as usize;
            breaks.note(name, &s);
        }
        assert!(left > 60, "{name}: the chicks never left");
    }
    breaks.at_most(0);
}

/// Nor is it folded sharply there. (What lies in loops is pulled out of them; that is not measured.)
#[test]
fn it_bends_like_a_rope_however_a_round_ends() {
    for name in ENDS {
        let mut show = Show::new(1, Rope::ending(name).unwrap());
        let loops = ["moustache", "dumpling"].contains(&name);
        while show.goes_on() && show.t < 8.0 {
            let Some(s) = show.look().filter(|s| matches!(s.scene, Scene::End(_))) else { continue };
            // On its way to the beak, and round the duck before it is drawn tight, it has loops, too.
            let most = if !loops { 1.2 } else if s.t < 0.36 { 2.8 } else { 1.5 };
            s.bends(name, most);
        }
    }
}

/// When they go home one chick takes the rope along. It runs in the way it lay, out of its loops, too: what still lies there does
/// not fly and does not shrink, and its end is not folded over.
#[test]
fn it_is_reeled_in_the_way_it_lay() {
    for name in ENDS {
        let mut show = Show::new(1, Rope::ending(name).unwrap());
        let (mut lay, mut looked) = (vec![], 0);
        while show.goes_on() {
            let Some(s) = show.look() else { continue };
            let now = spine(&s.line);
            if !matches!(show.rope.borrow().way, Way::Reeled(_)) {
                lay = now;
                continue;
            }
            // (Next to the chick it is drawn straight; and what that has in its wing goes along with it, behind the duck.)
            let stands = show.rope.borrow().shot.kids[0].at.x < 0.8 - chicks::POST;
            for p in now.iter().filter(|p| p.x > -0.2 && stands) {
                let far = lay.windows(2).map(|w| {
                    let on = w[1] - w[0];
                    p.distance(w[0] + on * ((*p - w[0]).dot(on) / on.length_squared().max(1e-9)).clamp(0.0, 1.0))
                });
                let far = far.fold(f32::MAX, f32::min);
                assert!(far < 0.12, "{name}, {:.2} s into {:?}: at {p:.2} the rope is {far:.2} from where it lay", s.t, s.scene);
            }
            // (What was wound round the duck turns back behind its heels. There is not so much room.)
            s.bends(name, if name == "dumpling" { 3.0 } else { 1.5 });
            looked += 1;
        }
        assert!(looked > 50, "{name}: {looked} pictures of it");
    }
}

/// Nobody has to wait until it is over: a new round begins, or something quite different.
#[test]
fn it_goes_round_the_duck_when_an_end_is_cut_short() {
    let mut breaks = Breaks::default();
    for name in ENDS {
        for again in [true, false] {
            let what = format!("{name}, then {}", if again { "a new round" } else { "a meal" });
            let mut show = Show::new(1, Rope::ending(name).unwrap());
            let from = if again { End::by_name(name).unwrap().board() as f64 + 0.5 } else { 2.0 };
            while show.t < from && show.goes_on() {}
            let long = show.look().unwrap().piece();
            if again {
                show.press();
            } else {
                show.pet.play(crate::acts::by_name("feed", "").unwrap(), 0.0);
            }
            let mut looked = 0;
            while show.t < from + 0.9 {
                show.goes_on();
                let Some(s) = show.look() else { continue };
                breaks.note(&what, &s);
                // (One end in the wing of a chick and the rest of it still over there: that would be a beam.)
                assert!(s.piece() < 1.5 * long.max(0.35), "{what}, after {:.2} s: a piece of it is {:.2} long", show.t - from, s.piece());
                looked += 1;
            }
            assert!(looked > if again { 50 } else { 15 }, "{what}: {looked} pictures with a rope");
        }
    }
    // (The moustache flies off: that is over in a blink.)
    breaks.at_most(1);
}

/// Slow and fast, quick-quick-slow, waves and a sneeze: seventy-five jumps, now early, now late, and the fall after them.
#[test]
fn it_goes_round_the_duck_at_every_pace() {
    let mut breaks = Breaks::default();
    for m in [1.0, -1.0] {
        let mut show = Show::new(2, Rope::new(true));
        let mut hand = plays(|n| (n < 75).then(|| m * [0.0, 0.6, -0.6, 0.85, -0.85, 0.3, -0.3][n as usize % 7]));
        let what = if m > 0.0 { "one game" } else { "the other one" };
        let mut fell = 0;
        while fell < 40 && show.goes_on() {
            hand(&mut show);
            let falls = matches!(show.rope.borrow().scene, Scene::End(_));
            fell += falls as usize;
            if !falls && (show.t * 60.0) as usize % 2 == 0 {
                continue;
            }
            let Some(s) = show.look() else { continue };
            breaks.note(what, &s);
            if !falls {
                // (The chicks stand close to the duck. So where the rope makes way for its feet it has little room for that.)
                s.bends(what, if s.scene == Scene::Enter { 1.4 } else { 1.2 });
            }
        }
        assert_eq!((show.rope.borrow().rules.n, fell), (75, 40), "{what}");
    }
    breaks.at_most(0);
}

/// By itself, with its own short rope: also when it trips, and when it makes a parcel of itself.
#[test]
fn it_goes_round_the_duck_when_nobody_plays() {
    for (what, seed, rope) in [("skips", 1, Rope::new(false)), ("trips", 3, Rope::new(false)), ("makes a parcel", 1, Rope::parcel())] {
        let (parcel, mut breaks) = (rope.solo.parcel, Breaks::default());
        let mut show = Show::new(seed, rope);
        while show.goes_on() {
            if let Some(s) = show.look() {
                breaks.note(what, &s);
            }
        }
        assert!(breaks.looked > 200, "{what}: {} pictures with a rope", breaks.looked);
        // (It turns round twice in half a second, before the rope is drawn tight.)
        breaks.at_most(if parcel { 6 } else { 0 });
    }
}

/// The rope as a moustache: it hangs there in round bends, its ends stay away from the eyes, and as long as it hangs there it
/// lives. The duck twirls it and looks at us, and both ends twitch.
#[test]
fn the_moustache_is_round_and_lives() {
    let mut show = Show::new(1, Rope::ending("moustache").unwrap());
    let mut seen = vec![];
    while show.goes_on() && show.t < 8.1 {
        if let Some(s) = show.look().filter(|s| s.t > 0.45) {
            s.bends("the moustache", 1.5);
            assert!(s.near > 0.16, "after {:.2} s it hangs {:.2} from the middle of an eye", s.t, s.near);
            let turned = show.rope.borrow().shot.pose.head.y;
            seen.push((s.t, [s.ends[0].y, s.ends[1].y, turned]));
        }
    }
    for from in [2.2, 4.4] {
        let some = || seen.iter().filter(|s| (from..from + 3.65).contains(&s.0));
        for (k, (what, least)) in [("one end", 0.10), ("the other end", 0.10), ("its head", 0.20)].into_iter().enumerate() {
            let [low, high] = [f32::min, f32::max].map(|f| some().map(|s| s.1[k]).reduce(f).unwrap());
            assert!(high - low > least, "from {from} s on {what} moves by {:.2}", high - low);
        }
    }
}

/// Flat as a pancake: its forehead is one soft surface. No bright patch stands out in the middle of it, below the curl.
#[test]
fn a_flat_forehead_has_no_patch() {
    let mut show = Show::new(1, Rope::ending("splat").unwrap());
    let mut looked = 0;
    while show.goes_on() && show.t < 0.78 {
        let Some(s) = show.look().filter(|s| s.t > 0.36) else { continue };
        let u = show.pet.unit();
        let f = show.pet.frame();
        let light = |x: f32, y: f32| {
            let [r, g, b, _] = f.body.px[y as usize * f.body.w + x as usize].map(|c| c as f32);
            0.3 * r + 0.59 * g + 0.11 * b
        };
        let (mid, half) = (0.5 * (s.eyes[0] + s.eyes[1]), 0.45 * (s.eyes[1].x - s.eyes[0].x));
        let rows: Vec<f32> = (0..).map(|k| s.top.y + 0.12 * u + k as f32).take_while(|y| *y < mid.y - 0.16 * u).collect();
        let more = rows.iter().map(|y| light(mid.x, *y) - 0.5 * (light(mid.x - half, *y) + light(mid.x + half, *y))).sum::<f32>() / rows.len() as f32;
        assert!(rows.len() > 3 && more < 5.0, "after {:.2} s the middle of its forehead is {more:.1} brighter than the rest, in {} rows", s.t, rows.len());
        looked += 1;
    }
    assert!(looked > 20);
}

/// Whoever comes down throws up dust. None of it lies on the feet or the belly, neither from one jump to the next nor when a round
/// ends; and all the same one sees it, on both sides.
#[test]
fn dust_lies_beside_the_duck_and_not_on_it() {
    for name in ENDS.into_iter().chain(["jumps"]) {
        let jumps = name == "jumps";
        let mut show = Show::new(3, Rope::ending(name).unwrap_or_else(|| Rope::new(true)));
        let mut hand = plays(|n| (n < 6).then_some(0.0));
        let mut seen = [0; 2];
        while show.goes_on() && show.t < if jumps { 7.0 } else { 3.0 } {
            if jumps {
                hand(&mut show);
            }
            if show.look().is_none() {
                continue;
            }
            let (at, unit) = (show.pet.spot - show.pet.corner(), show.pet.unit());
            let cam = Cam::new(at.x, at.y, unit, DOWN);
            // (The duck, the chicks and the rope: what is flat is not in it here.)
            let duck = show.pet.frame().body;
            let mut r = show.rope.borrow_mut();
            let paint = |r: &Rope| {
                let [mut over, mut under] = [0, 1].map(|_| Canvas::new(duck.w, duck.h));
                r.air(&mut over, &cam);
                r.ground(&mut under, duck, &cam);
                [over, under]
            };
            let dusty = paint(&r);
            let back = r.stage.swept();
            let bare = paint(&r);
            back(&mut r.stage);
            assert!(dusty[0].px[..] == bare[0].px[..], "{name}, {:.2} s into {:?}: dust lies on the duck", r.t, r.scene);
            for (i, (a, b)) in dusty[1].px.iter().zip(&bare[1].px).enumerate() {
                let far = (i % duck.w) as f32 - at.x;
                if duck.px[i][3] == 0 && far.abs() > 0.45 * unit && (0..3).any(|k| a[k].abs_diff(b[k]) > 6) {
                    seen[(far > 0.0) as usize] += 1;
                }
            }
        }
        // (Then it stands on its feet all the time, or it is only a chick that falls.)
        let stands = ["fly", "moustache", "hug"].contains(&name);
        assert!(stands || seen.iter().all(|n| *n > 800), "{name}: left and right of it one sees dust in {seen:?} pixels");
    }
}

/// Its own rope comes over its head from behind it to the front. There is no way but round the outside: what was behind its head
/// is not before its face in the next picture, neither the rope nor the grips.
#[test]
fn its_own_rope_comes_round_its_head() {
    let mut show = Show::new(3, Rope::new(false));
    let (mut was, mut before, mut over) = (None::<Seen>, 0.0, 0);
    while show.goes_on() {
        let now = show.look();
        let Way::Own(a) = show.rope.borrow().way else { continue };
        if let (Some(was), Some(s)) = (&was, now.as_ref().filter(|_| a > 0.3 * PI && a < 1.7 * PI)) {
            let through = s.spots.windows(2).zip(&was.spots[1..]).filter(|(w, was)| w[1].1 * was.1 < 0);
            let through: f32 = through.map(|(w, _)| w[1].0 - w[0].0).sum();
            assert!(through < 0.3, "after {:.2} s, turned by {a:.2}: {through:.2} of it is all at once on the other side of its head", show.t);
        }
        over += (before < PI && a >= PI) as usize;
        (was, before) = (now, a);
    }
    assert!(over > 3, "it came over its head {over} times");
}

/// Something else begins `after` so many seconds: we touch the duck, lift it or feed it. What one sees of its own rope from then on,
/// picture by picture.
fn cut_short(seed: u64, rope: Rope, after: f64, how: &str) -> Vec<Option<Seen>> {
    let mut show = Show::new(seed, rope);
    while show.t < after {
        assert!(show.goes_on(), "after {after:.2} s it is over");
    }
    let on_it = |show: &Show| show.pet.spot + Vec2::new(0.1, -0.7) * show.pet.unit();
    let mut seen = vec![show.look()];
    if how == "fed" {
        show.pet.play(crate::acts::by_name("feed", "").unwrap(), 0.3);
    } else {
        show.pet.pointer(Pointer::Down(on_it(&show)));
    }
    for k in 0..36 {
        show.goes_on();
        if how == "lifted" && k > 3 {
            show.pet.pointer(Pointer::Move(on_it(&show) + Vec2::new(6.0, -14.0)));
        } else if how == "touched" && k == 4 {
            show.pet.pointer(Pointer::Up(Vec2::ZERO));
        }
        seen.push(show.look());
    }
    seen
}

/// What it swings goes over its head and behind its back, wherever it is when something else begins. There is no way through its
/// belly.
#[test]
fn its_own_rope_is_put_behind_its_back_whenever_that_is() {
    let mut breaks = Breaks::default();
    for how in ["touched", "lifted", "fed"] {
        for k in 0..16 {
            let after = 1.5 + 0.27 * k as f64;
            let seen = cut_short(3, Rope::new(false), after, how);
            assert!(seen[24..].iter().all(|s| s.is_none()), "{how} after {after:.2} s: it still has it");
            seen.iter().flatten().for_each(|s| breaks.note(&format!("{how} after {after:.2} s"), s));
        }
    }
    breaks.at_most(0);
}

/// What it has wound round itself falls to its feet, and is drawn away from there. It does not vanish from one picture to the next.
#[test]
fn what_it_wound_round_itself_does_not_vanish() {
    let mut breaks = Breaks::default();
    for how in ["touched", "lifted", "fed"] {
        for k in 0..12 {
            let after = 5.0 + 0.55 * k as f64;
            let what = format!("{how} after {after:.2} s");
            let seen = cut_short(1, Rope::parcel(), after, how);
            assert!(seen[24..].iter().all(|s| s.is_none()), "{what}: it still has it");
            for w in seen.windows(2) {
                let [was, now] = [0, 1].map(|i| w[i].as_ref().map_or(0.0, |s| s.shown));
                assert!(was - now < 6.0, "{what}: in one picture {was:.1} of the rope is seen, in the next one {now:.1}");
            }
            seen.iter().flatten().for_each(|s| breaks.note(&what, s));
        }
    }
    breaks.at_most(0);
}

/// Where it falls while the duck looks after its chicks it lies in one wide bow, and not in corners like a bracket.
#[test]
fn it_falls_in_a_soft_bow() {
    let mut show = Show::new(1, Rope::ending("fly").unwrap());
    while show.goes_on() && show.t < 3.0 {
        if let Some(s) = show.look() {
            let (turn, at) = folds(&spine(&s.line), 0.4);
            assert!(turn < 0.9, "{:.2} s into {:?}: the rope turns by {turn:.1} at {at:.2}", s.t, s.scene);
        }
    }
}

/// It lands on its bottom, is pressed flat and throws up its legs. They are still its own: no foot is up in the air over its head.
#[test]
fn a_flat_duck_has_its_feet_on() {
    let mut show = Show::new(1, Rope::ending("butt").unwrap());
    while show.goes_on() && show.t < 1.2 {
        if let Some(s) = show.look() {
            assert!(s.feet < 0.06, "{:.2} s into {:?}: its feet are {:.2} over its head", s.t, s.scene, s.feet);
        }
    }
}

/// The board with the result is there to be read: the rope is not drawn across it, however a round ends. And thrown out of the way
/// it does not lie on the toes either.
#[test]
fn it_does_not_lie_on_the_words() {
    for name in ENDS {
        let (mut show, mut looked) = (Show::new(1, Rope::ending(name).unwrap()), 0);
        while show.goes_on() {
            let Some(s) = show.look().filter(|s| matches!(s.scene, Scene::End(_))) else { continue };
            let r = show.rope.borrow();
            let (board, Scene::End(e)) = (r.lifted(), s.scene) else { continue };
            // (Until then it is still on its way up from behind the duck.)
            if s.t < e.board() + 0.6 {
                continue;
            }
            let toes = s.spots.iter().filter(|p| p.1 == 1).count();
            assert!(name != "toss" || toes == 0, "{:.2} s after that it lies across the toes, for {toes} spots", s.t);
            // (So wide and so high is the largest of them, from the middle of its lower edge.)
            let beside = |p: &Vec3| {
                let p = glam::Mat2::from_angle(board.lean) * (r.flat(*p) - board.at);
                (p.x.abs() - 0.86).max(-p.y).max(p.y - 1.05)
            };
            let far = spine(&s.line).iter().map(beside).fold(f32::MAX, f32::min);
            assert!(far > THICK, "{name}, {:.2} s after that: the rope is {far:.3} from the board", s.t);
            looked += 1;
        }
        assert!(looked > 200, "{name}: {looked} pictures");
    }
}

/// When all is over it goes on standing there just as it stood, and so do its wings and its head: whatever it does next begins from
/// there.
#[test]
fn from_its_last_picture_it_goes_on_as_it_stands() {
    let start = Now { unix: 1.8e9, hour: 15, minute: 0, month: 6, day: 15, weekday: 1 };
    for name in ["end:fly", "end:splat", "end:toss", "end:hug", "alone"] {
        let mut p = Pet::new(1, start);
        p.memory.born = 1.7e9;
        p.begin();
        p.play(crate::acts::by_name("rope", name).unwrap(), 0.0);
        let (mut t, mut left, mut most) = (0.0, 12, [0.0f32; 4]);
        while left > 0 {
            let was = p.plain;
            t += 1.0 / 60.0;
            p.tick(1.0 / 60.0, start.later(t));
            assert!(t < 40.0, "{name}: it never ends");
            if p.doing() != "rope" {
                left -= 1;
                let now = p.plain;
                let by = [now.wing[0].raise - was.wing[0].raise, now.head.x - was.head.x, now.squash - was.squash, now.beak - was.beak];
                most = std::array::from_fn(|i| most[i].max(by[i].abs()));
            }
        }
        println!("{name}: {t:.2} s, at most {most:.3?} at once");
        assert!(most[0] < 0.03 && most[1] < 0.01 && most[2] < 0.005 && most[3] < 0.03, "{name}: its wing, its head, its belly and its beak move by {most:.3?} at once");
    }
}

/// It trips, and its wings fly out: that is quick, but they do not jump there, nor hang down first.
#[test]
fn when_it_trips_its_wings_do_not_jump() {
    let mut fell = 0;
    for seed in [3, 7, 11] {
        let mut trips = false;
        let mut show = Show::new(seed, Rope::new(false));
        let mut last = [0, 1].map(|i| show.pet.plain.wing[i].raise);
        while show.goes_on() {
            let now = [0, 1].map(|i| show.pet.plain.wing[i].raise);
            let by = (0..2).map(|i| (now[i] - last[i]).abs()).fold(0.0, f32::max);
            assert!(by < 0.16, "seed {seed}, after {:.2} s a wing goes from {:.2?} to {:.2?} at once", show.t, last, now);
            last = now;
            // (It is ashamed of it.)
            trips |= show.pet.plain.face.blush > 0.9;
        }
        fell += trips as usize;
    }
    assert!(fell > 0, "it never trips");
}

/// Something else begins while it swings its own rope, wherever that is just then: before its feet, before its face, over its head.
/// It comes down behind its back, and nobody sees it vanish: a picture earlier there was hardly anything of it left to be seen.
#[test]
fn its_own_rope_comes_down_behind_it() {
    let mut breaks = Breaks::default();
    for i in 0..16 {
        let from = 2.6 + 0.05 * i as f64;
        let mut show = Show::new(7, Rope::new(false));
        while show.t < from && show.goes_on() {}
        show.pet.play(crate::acts::by_name("feed", "").unwrap(), 0.25);
        // Thirty pictures a second, as on many a screen.
        let (mut shown, mut looked) = (vec![], 0);
        while let Some(s) = show.look() {
            breaks.note(&format!("put away after {from:.2} s"), &s);
            shown.push(s.shown.max(0.0));
            (0..2).for_each(|_| { show.goes_on(); });
            looked += 1;
            assert!(looked < 18, "{from:.2} s: it is still there after {looked} pictures");
        }
        shown.push(0.0);
        let most = shown.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max);
        println!("{from:.2} s: {shown:.1?}");
        assert!(most < 2.7, "{from:.2} s: {most:.1} of it vanish from one picture to the next: {shown:.1?}");
    }
    breaks.at_most(0);
}
