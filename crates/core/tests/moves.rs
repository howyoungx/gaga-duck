//! Moving over the desktop: what has to be right in every single picture while it walks, hides behind the edge of the
//! screen, or goes after the pointer.
mod common;
use common::*;
use gaga_core::acts::walk::{Walk, CALM, HAPPY, LOW, RUN};
use gaga_core::acts::{self, edge, Act, Ctx, Flow};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::look::HIP;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Pet, Pointer, World};
use gaga_core::synth::Sound;
use gaga_core::util::{Now, Rng};
use std::cell::RefCell;
use std::rc::Rc;

const FRAME: f64 = 1.0 / 60.0;

/// It stands there with its feet at `x`, as large as that, and begins this act.
fn play(l: &mut Life, name: &str, with: &str, x: f32, size: u8) {
    l.again(at(0, 15, 0), None);
    l.p.settings.size = size;
    l.p.spot.x = x;
    l.p.come_home();
    l.p.home = l.p.spot;
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(1.0);
    l.p.play(acts::by_name(name, with).unwrap(), 0.3);
    l.forget();
}

/// How far the foot that moves less goes, from one picture to the next (pixels), until it has walked three units.
fn slips(l: &mut Life, with: &str, size: u8, runs: bool) -> f32 {
    play(l, "walk", with, 960.0, size);
    let (start, mut was, mut worst) = (l.p.spot.x, None::<[Vec2; 2]>, 0.0f32);
    for i in 0.. {
        l.step(FRAME);
        l.p.frame();
        let feet = l.p.feet();
        if let Some(w) = was {
            // When it runs, its heel comes up while the toes still push: that is no slip. And first it spins round.
            let far = [0, 1].map(|i| if runs { (feet[i].x - w[i].x).abs() } else { feet[i].distance(w[i]) });
            if !runs || l.p.pose().yaw.abs() > 0.95 {
                worst = worst.max(far[0].min(far[1]));
            }
        }
        was = Some(feet);
        if (l.p.spot.x - start).abs() > 2.99 * l.p.unit() {
            break;
        }
        assert!(i < 1200, "{with}: it does not get there");
    }
    worst
}

#[test]
fn a_foot_that_stands_is_nailed_to_the_desktop() {
    let mut l = Life::new(at(0, 15, 0));
    for size in 0..3 {
        for with in ["3,0", "-3,0", "3,0,low", "-3,0,low"] {
            let slip = slips(&mut l, with, size, false);
            assert!(slip <= 0.3, "{with}, size {size}: the foot it stands on moves {slip} pixels");
        }
    }
    for with in ["3,0,run", "-3,0,run"] {
        let slip = slips(&mut l, with, 1, true);
        assert!(slip <= 0.3, "{with}: the foot it stands on moves {slip} pixels");
    }
}

/// How far the lower one of its feet is below its hips (duck units), and whether both hang on it in the picture: from its
/// belly one gets to them without leaving it.
fn stands(p: &mut Pet) -> (f32, bool) {
    let (hip, belly, unit) = (p.where_is(HIP), p.where_is(HIP + Vec3::Y * 0.3), p.unit());
    // Only what is around its legs: so many pixels.
    let from = (belly - Vec2::new(1.1 * unit, 2.0)).floor();
    let (w, h) = ((2.2 * unit) as usize, (1.2 * unit) as usize);
    let f = p.frame();
    let (left, top) = (from.x as i32 - f.x, from.y as i32 - f.y);
    let ink = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < f.body.w && (y as usize) < f.body.h && f.body.px[y as usize * f.body.w + x as usize][3] > 120;
    let solid: Vec<bool> = (0..w * h).map(|i| ink(left + (i % w) as i32, top + (i / w) as i32)).collect();
    let feet = p.feet();
    let at = |q: Vec2| (q.y - from.y) as usize * w + (q.x - from.x) as usize;
    let (mut seen, mut next) = (vec![false; w * h], vec![at(belly)]);
    while let Some(i) = next.pop() {
        if !seen[i] && solid[i] {
            seen[i] = true;
            next.extend([i.checked_sub(w), i.checked_sub(1), Some(i + 1), Some(i + w)].into_iter().flatten().filter(|i| *i < w * h));
        }
    }
    let low = feet.iter().map(|q| (q.y - hip.y) / unit).fold(f32::MIN, f32::max);
    // The ball of a foot is its lowest spot, right at its rim.
    let near = |q: Vec2| (0..36).any(|i| seen[at(q + Vec2::new((i % 4) as f32 * 3.0 - 4.5, (i / 4) as f32 - 7.0)).min(w * h - 1)]);
    (low, feet.into_iter().all(near))
}

/// Its legs are short. Whatever takes it up or down the desktop, a walk, its bed or a game that needs room, or the way back
/// home: its feet come along one after the other. None stays behind on the ground, none hangs in the air below it.
#[test]
fn its_feet_stay_under_it_when_it_goes_up_or_down() {
    let mut l = Life::new(at(0, 15, 0));
    let look = |l: &mut Life, secs: f64, what: &str| {
        let (from, mut way) = (l.p.spot.y, 0.0f32);
        for i in 0..(secs / FRAME) as usize {
            l.step(FRAME);
            way = way.max((l.p.spot.y - from).abs() / l.p.unit());
            if i % 2 == 0 {
                continue;
            }
            let (low, whole) = stands(&mut l.p);
            // (Standing it is 0.26, at the longest step on level ground 0.4.)
            assert!(low < 0.56 && whole, "{what}: after {:.2} s a foot is {low:.2} below its hips, on it: {whole}", i as f64 * FRAME);
        }
        assert!(way > 0.3, "{what}: it only went {way} up or down");
    };
    // At the very bottom of the screen, where it stands when nobody has moved it.
    let low = |l: &mut Life, now: Now, x: f32, size: u8| {
        l.again(now, None);
        l.p.settings.size = size;
        l.p.spot = Vec2::new(x, DESK.h - 1.0);
        l.p.come_home();
        l.p.home = l.p.spot;
        l.go(1.0);
    };
    for with in ["0,-1", "0,1", "0,-1,happy", "0,1,happy", "1,-1,run", "-1,1,run", "0,1,run", "-1,1,low"] {
        play(&mut l, "walk", with, 960.0, 1);
        look(&mut l, 2.5, with);
    }
    for size in 0..3 {
        for x in [1200.0, 1900.0, 20.0] {
            low(&mut l, at(0, 15, 0), x, size);
            l.p.command([id::BED, id::EVENING, id::BED][size as usize]);
            look(&mut l, 3.5, &format!("to bed, size {size}, from {x}"));
        }
        for (game, name) in [(id::ROPE, "rope"), (id::CATCH, "catch")] {
            low(&mut l, at(0, 15, 0), [1200.0, 1900.0, 20.0][size as usize], size);
            // (For a game it goes down from the top of the screen: at the bottom it has all the room it needs.)
            l.p.spot.y = 0.0;
            l.p.come_home();
            l.p.home = l.p.spot;
            l.go(1.0);
            l.p.command(game);
            look(&mut l, 2.5, &format!("{name}, size {size}"));
        }
    }
    // By itself, at its hour.
    low(&mut l, at(0, 22, 29), 1200.0, 1);
    l.p.world = there(20.5);
    while l.p.doing() != "sleep" {
        l.step(0.25);
        assert!(l.now.unix < at(0, 22, 35).unix, "it does not go to bed");
    }
    look(&mut l, 9.0, "to bed by itself");
    // And in the morning down again, to where it was.
    l.go(BED);
    assert!(l.p.asleep());
    l.p.command(id::UP);
    look(&mut l, 12.0, "out of bed");
}

/// With its back to us it is called away: it turns round this way or that way, and does not begin with one of them and end with the other.
/// (Both are nearly as long then, and where it is to look goes on turning, too.)
#[test]
fn it_turns_round_one_way_and_not_the_other() {
    let mut turned = 0;
    for (by, after) in [id::BED, id::ROPE, id::SIGN, id::EAT].into_iter().flat_map(|by| (0..9).map(move |k| (by, 0.6 + 0.15 * k as f64))) {
        let mut l = Life::new(at(0, 21, 0));
        play(&mut l, "balk", "hide.first,hide", 960.0, 1);
        for _ in 0..(after / FRAME).round() as usize {
            l.step(FRAME);
        }
        let from = l.p.pose().yaw;
        l.p.command(by);
        let mut was = from;
        let ways: Vec<f32> = (0..20).map(|_| {
            l.step(FRAME);
            let now = l.p.pose().yaw;
            let by = (now - was + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            was = now;
            by
        }).collect();
        let [left, right] = [-1.0, 1.0].map(|s| ways.iter().map(|w| (w * s).max(0.0)).sum::<f32>());
        turned += (from.abs() > 2.6) as usize;
        assert!(from.abs() < 2.6 || left.min(right) < 0.35, "{by} after {after:.2} s: it turns by {left:.2} to the left and by {right:.2} to the right");
    }
    assert!(turned > 6, "only {turned} times it had its back to us");
}

/// It sits up on its egg with both feet out in front, and is called away. By the time they get down to the ground and its belly is still up
/// there, they are under that: else they would stand far before it, on legs as long and thin as those of a stork.
#[test]
fn from_its_egg_its_feet_come_in_under_it() {
    for (by, after) in [(id::BED, 8.0), (id::ROPE, 6.0), (id::SIGN, 9.0), (id::EAT, 7.0)] {
        let mut l = Life::new(at(0, 21, 0));
        play(&mut l, "brood", "12", 960.0, 1);
        for _ in 0..(after / FRAME) as usize {
            l.step(FRAME);
        }
        assert!(l.p.pose().hips.y > 0.2, "it does not sit on its egg");
        l.p.command(by);
        let mut down = 0;
        for k in 0..24 {
            l.step(FRAME);
            let p = l.p.pose();
            for f in p.foot.iter().filter(|f| p.hips.y > 0.10 && f.at.y < 0.10) {
                down += 1;
                assert!(f.at.z < 0.20, "{by}, picture {k}: a foot stands {:.2} ahead of a belly that is {:.2} up", f.at.z, p.hips.y);
            }
        }
        assert!(down > 1, "{by}: its feet never get down");
    }
}

#[test]
fn it_gets_exactly_there_at_any_frame_rate() {
    let mut l = Life::new(at(0, 15, 0));
    for with in ["2.5,0", "-2.5,-0.2,low", "2.5,0.1,happy", "-2.5,0,run"] {
        let mut took = Vec::new();
        for dt in [1.0 / 144.0, FRAME, 0.05, 0.125] {
            play(&mut l, "walk", with, 960.0, 1);
            let (start, mut far) = (l.p.spot, with.split(','));
            let mut by = || far.next().unwrap().parse::<f32>().unwrap() * 100.0;
            let to = start + Vec2::new(by(), by());
            let (mut t, mut there) = (0.0, None);
            while l.p.doing() == "walk" {
                l.step(dt);
                t += dt;
                if there.is_none() && l.p.spot.distance(to) < 1.0 {
                    there = Some(t);
                }
                assert!(t < 15.0, "{with}: still walking at {}", l.p.spot);
            }
            assert!(l.p.spot.distance(to) < 0.5, "{with}: it ends {} and not {to}", l.p.spot);
            took.push(there.unwrap());
        }
        assert!(took.iter().all(|t| (t / took[1] - 1.0).abs() < 0.12), "{with}: it takes {took:?} seconds, by frame rate");
    }
}

/// People type: it finishes its step and stands on both feet, and goes on when they have finished.
/// A scene that borrows the walk, with a clock that is so many seconds ahead. How far it went in every step.
struct Scene(Walk, f32, Rc<RefCell<Vec<f32>>>);

impl Act for Scene {
    fn name(&self) -> &'static str {
        "scene"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        c.t += self.1;
        let flow = self.0.step(c);
        c.t = t;
        self.2.borrow_mut().push(c.walk.x);
        flow
    }
}

#[test]
fn a_scene_can_borrow_the_walk() {
    let mut l = Life::new(at(0, 15, 0));
    // The slower it goes, the longer it takes to get going.
    for (gait, long) in [(LOW, 1.5), (CALM, 1.0), (HAPPY, 1.0), (RUN, 0.7)] {
        for ahead in [0.0, long] {
            play(&mut l, "idle", "", 960.0, 1);
            let went = Rc::new(RefCell::new(Vec::new()));
            l.p.play(Box::new(Scene(Walk::with(Vec2::new(2.0, 0.0), gait), ahead, went.clone())), 0.3);
            while l.p.doing() == "scene" {
                l.step(FRAME);
            }
            let went = went.borrow();
            // It comes running in; or it begins from where it stands.
            let first = went[0] / (gait.hz * gait.step * FRAME as f32);
            assert!(if ahead > 0.0 { first > 0.5 } else { first < 0.05 }, "{gait:?}, {ahead} s ahead: begins with {first} of its speed");
            // Then there is time to look back once more.
            let rest = went.iter().rev().take_while(|d| **d == 0.0).count() as f64 * FRAME;
            assert!((1.35..2.5).contains(&rest), "{gait:?}: stands there for {rest} s");
        }
    }
}

#[test]
fn it_stands_still_while_somebody_types() {
    let mut l = Life::new(at(0, 15, 0));
    play(&mut l, "walk", "4,0", 960.0, 1);
    let to = l.p.spot.x + 400.0;
    l.go(1.0);
    l.p.world.typing = true;
    for _ in 0..70 {
        l.step(FRAME);
    }
    let (spot, feet) = (l.p.spot, { l.p.frame(); l.p.feet() });
    for _ in 0..300 {
        l.step(FRAME);
        assert_eq!(l.p.spot, spot);
    }
    l.p.frame();
    let moved = [0, 1].map(|i| l.p.feet()[i].distance(feet[i]));
    assert!(moved[0].max(moved[1]) < 1.0, "its feet move by {moved:?}");
    l.p.world.typing = false;
    l.go(8.0);
    assert!((l.p.spot.x - to).abs() < 0.5, "at {}, not at {to}", l.p.spot.x);
}

/// There is no way through the edge of the screen: it stops there and is content.
#[test]
fn it_stops_at_the_edge_of_the_screen() {
    let mut l = Life::new(at(0, 15, 0));
    for (with, x) in [("9,0", 1700.0), ("9,0,run", 1700.0), ("-9,0", 220.0), ("-9,0.5,happy", 220.0)] {
        play(&mut l, "walk", with, x, 1);
        for _ in 0..600 {
            l.step(FRAME);
            assert_eq!(l.p.keep(l.p.spot), l.p.spot, "{with}: it stands behind the edge");
            if l.p.doing() != "walk" {
                break;
            }
        }
        assert_ne!(l.p.doing(), "walk", "{with}");
        assert!((l.p.spot.x - 960.0).abs() > 859.0, "{with}: it stops at {}", l.p.spot);
    }
}

/// As far at the edge as it may stand, all of it is to be seen, the tips of its wings too: in every size, and however
/// large the screen draws everything.
#[test]
fn its_wings_do_not_end_behind_the_edge_of_the_screen() {
    let mut l = Life::new(at(0, 15, 0));
    for (size, scale) in [(0, 1.0), (1, 1.0), (2, 1.0), (1, 2.0)] {
        for x in [0.0, 1600.0] {
            play(&mut l, "idle", "", 800.0, size);
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 1200.0, scale }];
            l.p.spot = Vec2::new(x, 1100.0);
            l.p.come_home();
            for i in 0..40 {
                l.step(0.1);
                let f = l.p.frame();
                let lost = f.body.px.iter().enumerate().filter(|(k, c)| c[3] > 120 && !(0..1600).contains(&(f.x + (k % f.body.w) as i32))).count();
                assert_eq!(lost, 0, "size {size} at {scale}, put at {x}, picture {i}: so many of its pixels are behind the edge");
            }
        }
    }
}

/// How much of all that is seen of it lies beside the screen, 0 to 1.
fn lost(p: &mut Pet) -> f32 {
    let f = p.frame();
    let (mut all, mut n) = (0, 0);
    for (i, (b, a)) in f.body.px.iter().zip(&f.air.px).enumerate() {
        if b[3].max(a[3]) > 120 {
            (all, n) = (all + 1, n + !(0..DESK.w as i32).contains(&(f.x + (i % f.body.w) as i32)) as u32);
        }
    }
    n as f32 / all.max(1) as f32
}

/// Close to the edge of the screen its own little scenes turn to the side where there is room for them.
#[test]
fn close_to_the_edge_its_little_scenes_stay_on_the_screen() {
    let mut l = Life::new(at(0, 15, 0));
    let own = acts::big::all().map(|n| ("big", n)).chain(["oneleg", "dabble", "preen"].map(|n| ("gesture", n))).chain([("brood", "8")]);
    for (i, (name, with)) in own.enumerate() {
        for x in [0.0, DESK.w] {
            play(&mut l, name, with, x, (i % 2) as u8);
            let (doing, mut t, mut worst) = (l.p.doing(), 0.0, (0.0f32, 0.0));
            while l.p.doing() == doing && t < 40.0 {
                (0..15).for_each(|_| l.step(FRAME));
                t += 0.25;
                let share = lost(&mut l.p);
                if share > worst.0 {
                    worst = (share, t);
                }
            }
            assert!(worst.0 < 0.10, "{name} {with}, put at {x}: {:.0} % of it are behind the edge after {} s", 100.0 * worst.0, worst.1);
        }
    }
}

/// If a scene needs more room than there is, it goes a few steps for that, and home again when it is over; also if it does
/// not walk about otherwise.
#[test]
fn it_makes_room_for_a_scene_and_goes_home_again() {
    let mut l = Life::new(at(0, 15, 0));
    for x in [0.0, DESK.w] {
        play(&mut l, "big", "snow", x, 1);
        (l.p.settings.roam, l.p.world) = (false, there(60.0));
        let home = l.p.spot;
        l.go(8.0);
        assert!(l.p.doing() == "snow" && (l.p.spot.x - home.x).abs() > l.p.unit(), "it does {} at {}", l.p.doing(), l.p.spot);
        // To its end; or somebody pokes it in the middle of it.
        if x > 0.0 {
            let q = l.belly();
            l.p.pointer(Pointer::Down(q));
            l.step(FRAME);
            l.p.pointer(Pointer::Up(q));
            l.p.pointer(Pointer::Move(Vec2::new(900.0, 100.0)));
            l.go(90.0);
        } else {
            l.go(19.0);
        }
        assert!(l.p.spot.distance(home) < 1.0 && l.p.home == home, "it lives at {home}, and is at {}: {:?}", l.p.spot, l.did);
    }
}

/// Both games go on right where it stands: its friends stand on the same line as it does, and there is nothing around them. But at the
/// top of a screen they need more room above it: there it goes down for that. If something cuts in then, it comes home again by
/// itself; on a page, too, which shows it larger than its games.
#[test]
fn it_comes_home_from_a_game_that_was_cut_short() {
    let mut l = Life::new(at(0, 15, 0));
    let live = |l: &mut Life, secs: usize, larger: f32| {
        for _ in 0..secs * 4 {
            l.p.areas[0].scale = if matches!(l.p.doing(), "rope" | "catch") { 1.0 } else { larger };
            l.step(0.25);
        }
    };
    for (size, y, larger) in [(0, DESK.h, 1.0), (1, DESK.h, 1.0), (2, DESK.h, 1.0), (1, 0.0, 1.0), (1, DESK.h, 1.95)] {
        for game in [id::ROPE, id::CATCH] {
            // They give it something to eat; or hide it, and call it back; or choose the same once more, and nobody plays.
            for cut in [&[id::EAT][..], &[id::HIDE, id::SHOW], &[game]] {
                l.again(at(0, 15, 0), None);
                (l.p.settings.size, l.p.settings.roam, l.p.areas[0].scale) = (size, false, larger);
                l.p.spot = Vec2::new(960.0, y);
                l.p.come_home();
                l.p.home = l.p.spot;
                l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
                l.p.pointer(Pointer::Move(Vec2::new(10.0, 600.0)));
                live(&mut l, 1, larger);
                let home = l.p.spot;
                l.p.command(game);
                live(&mut l, 4, larger);
                let off = (l.p.spot - home) / l.p.unit();
                let stays = y > 0.0;
                assert!(if stays { off == Vec2::ZERO } else { off.y.abs() > 0.3 }, "size {size}, {larger}: game {game} is played {off} from its home");
                for id in cut {
                    l.forget();
                    l.p.command(*id);
                    live(&mut l, 4, larger);
                    // As the program around it does.
                    l.p.hidden = l.asked.contains(&Ask::Hide);
                }
                l.p.world = there(60.0);
                l.forget();
                live(&mut l, 180, larger);
                assert!(l.p.spot.distance(home).max(l.p.home.distance(home)) < 0.02 * l.p.unit(), "size {size}, {larger}: game {game}, and then {cut:?}: it lives at {home}, and is at {}: {:?}", l.p.spot, l.did);
            }
        }
    }
}

/// Somebody begins to type while it is on its way to where there is room for a scene: it puts its foot down, stands there as
/// long as they type, and goes on afterwards.
#[test]
fn on_its_way_to_a_scene_it_stands_still_while_people_type() {
    let mut l = Life::new(at(0, 15, 0));
    play(&mut l, "big", "snow", 0.0, 1);
    l.go(1.0);
    let (home, at, u) = (l.p.home.x, l.p.spot.x, l.p.unit());
    assert!(at > home + 0.05 * u, "it has not set out: it lives at {home}, and is at {at}");
    l.p.world = World { typing: true, ..there(0.5) };
    l.go(1.0);
    let stop = l.p.spot.x;
    l.go(20.0);
    assert!(stop - at < 0.4 * u && l.p.spot.x == stop, "they began to type when it was at {at}; it was at {stop}, and is at {}", l.p.spot.x);
    l.p.world = there(5.0);
    l.go(4.0);
    assert!(l.p.doing() == "snow" && l.p.spot.x > home + u, "it does {} at {}", l.p.doing(), l.p.spot.x);
}

/// Where people put it is on disk a moment later, once, and not only when it is time for the next saving: whoever pulls the
/// plug finds it there again. While it stands there, or walks about by itself, nothing is written.
#[test]
fn where_it_is_put_is_saved_at_once() {
    let mut l = Life::new(at(0, 15, 0));
    play(&mut l, "idle", "", 900.0, 1);
    // (Somebody has been there for it today already: the first time on a day is written down at once, grow/mod.rs.)
    l.p.mood.care(gaga_core::mood::Care::Pinch, l.p.now);
    l.go(3.0);
    l.forget();
    l.go(5.0);
    assert!(!l.asked.contains(&Ask::Save), "it only stands there");
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)));
    for i in 1..=30 {
        l.p.pointer(Pointer::Move(q - Vec2::new(12.0 * i as f32, 0.0)));
        l.step(FRAME);
    }
    l.go(2.0);
    assert!(!l.asked.contains(&Ask::Save), "it is still in their hand");
    l.p.pointer(Pointer::Up(q - Vec2::new(360.0, 0.0)));
    l.go(2.5);
    let saved = l.asked.iter().filter(|a| **a == Ask::Save).count();
    assert_eq!(saved, 1, "put down at {}", l.p.spot);
    assert!((l.p.home.x - 540.0).abs() < 40.0, "it lives at {}", l.p.home);
    l.go(5.0);
    assert_eq!(l.asked.iter().filter(|a| **a == Ask::Save).count(), saved, "and again");
}

/// How wide the part of it is that is on this screen (duck units), how many pixels that is, and whether anything at all
/// is drawn beside the screen.
fn seen(p: &mut Pet, a: Area) -> (f32, usize, bool) {
    let u = p.unit();
    let f = p.frame();
    let (mut wide, mut n, mut over) = (0, 0, false);
    for x in 0..f.body.w {
        let on = (a.x..a.x + a.w).contains(&(f.x as f32 + x as f32));
        let column = (0..f.body.h).filter(|y| f.body.px[y * f.body.w + x][3] > 120).count();
        if on {
            (wide, n) = (wide + (column > 0) as usize, n + column);
        } else {
            over |= (0..f.body.h).any(|y| f.body.px[y * f.body.w + x][3].max(f.air.px[y * f.air.w + x][3]) > 0);
        }
    }
    (wide as f32 / u, n, over)
}

const LEFT_ONE: Area = Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 };
const RIGHT_ONE: Area = Area { x: 1600.0, y: -100.0, w: 1920.0, h: 1000.0, scale: 1.25 };

/// Behind the edge, whatever the pointer does: some of it can always be seen and pressed, and not a pixel of it, of its
/// shadow or of what it says is on the wrong side. (The pointer comes, stays for a while, and goes away again.)
fn hide_and_seek(size: u8) {
    let mut l = Life::new(at(0, 15, 0));
    let mut r = Rng::new(size as u64 + 3);
    for (with, a) in [("left", LEFT_ONE), ("right", RIGHT_ONE)] {
        let side = if with == "left" { -1.0 } else { 1.0 };
        let edge = if with == "left" { a.x } else { a.x + a.w };
        let begin = |l: &mut Life| {
            play(l, "edge", with, 960.0, size);
            l.p.areas = vec![LEFT_ONE, RIGHT_ONE];
            l.p.spot = Vec2::new(edge - side * 0.9 * a.scale * 100.0, 780.0);
            l.p.come_home();
        };
        begin(&mut l);
        let (mut hand, mut to, mut missing, mut rounds) = (Vec2::new(700.0, 300.0), Vec2::new(700.0, 300.0), 0.0, 0);
        for i in 0..60 * 60 {
            if r.chance(0.012) {
                let near = Vec2::new(edge - side * r.range(0.0, 200.0), 780.0 - r.range(0.0, 250.0));
                to = if r.chance(0.6) { near } else { Vec2::new(edge - side * r.range(300.0, 1200.0), r.range(100.0, 850.0)) };
            }
            hand = hand.lerp(to, 0.08);
            l.p.pointer(Pointer::Move(hand.clamp(Vec2::new(a.x, a.y), Vec2::new(a.x + a.w - 1.0, a.y + a.h))));
            l.step(FRAME);
            if l.p.doing() != "edge" {
                // It has come out by itself. Once more!
                rounds += 1;
                begin(&mut l);
                continue;
            }
            if i % 3 == 0 {
                let (wide, n, over) = seen(&mut l.p, a);
                assert!(!over, "{with}, size {size}: something is drawn behind the edge after {} s", i / 60);
                missing = if wide < 0.45 || n < 400 { missing + 0.05 } else { 0.0 };
                assert!(missing < 0.2, "{with}, size {size}: only {wide} of it can be seen, {n} pixels, after {} s", i / 60);
            }
        }
        assert!(rounds > 0, "{with}, size {size}: it never comes out");
    }
}
#[test]
fn some_of_it_can_always_be_seen_behind_the_edge_small() {
    hide_and_seek(0);
}
#[test]
fn some_of_it_can_always_be_seen_behind_the_edge_medium() {
    hide_and_seek(1);
}
#[test]
fn some_of_it_can_always_be_seen_behind_the_edge_large() {
    hide_and_seek(2);
}

#[test]
fn pressed_it_pops_back_onto_the_screen() {
    let mut l = Life::new(at(0, 15, 0));
    for (with, x) in [("left", 50.0), ("right", 1870.0)] {
        for size in 0..3 {
            play(&mut l, "edge", with, x, size);
            l.go(4.0);
            l.forget();
            assert!(l.p.keep(l.p.spot).distance(l.p.spot) > 0.5 * l.p.unit(), "{with}: it does not hide");
            let q = target(&mut l.p, DESK);
            assert!(l.p.pointer(Pointer::Down(q)));
            l.step(0.1);
            l.p.pointer(Pointer::Up(q));
            let mut pops = 0;
            for _ in 0..60 {
                l.p.tick(FRAME as f32, l.now);
                pops += l.p.cues().iter().filter(|c| c.sound == Sound::Pop).count();
            }
            assert_eq!((l.p.doing(), pops), ("edge", 1), "{with}, size {size}");
            let away = x.min(1920.0 - x).min((l.p.spot.x - if with == "left" { 0.0 } else { 1920.0 }).abs());
            assert!(l.p.keep(l.p.spot) == l.p.spot && away > 0.0, "{with}, size {size}: it stands at {}", l.p.spot);
            assert!(l.p.home.distance(l.p.spot) < 0.5, "{with}, size {size}: it lives at {}, it stands at {}", l.p.home, l.p.spot);
            l.go(2.0);
            assert_ne!(l.p.doing(), "edge");
            assert_eq!(edge::near(&l.p), None, "{with}: it would hide again");
        }
    }
}

/// Hidden there on the right or on the left of `DESK`, for a while already. (Without a word: a click on one of those that
/// can be answered is an answer.)
fn hidden(l: &mut Life, side: f32, size: u8, seed: u64) {
    play(l, "edge", if side > 0.0 { "right" } else { "left" }, if side > 0.0 { 1870.0 } else { 50.0 }, size);
    (l.p.rng, l.p.settings.talk) = (Rng::new(seed), false);
    l.p.pointer(Pointer::Move(Vec2::new(960.0, 300.0)));
    l.go(4.0 + (seed % 7) as f64);
    l.forget();
}
/// The pointer goes there within so many seconds, the way hands do: it starts softly and lands softly.
fn hand(l: &mut Life, from: Vec2, to: Vec2, secs: f32) {
    let n = (secs * 60.0).ceil() as usize;
    for i in 1..=n {
        let t = i as f32 / n as f32;
        l.p.pointer(Pointer::Move(from.lerp(to, t * t * t * (10.0 - 15.0 * t + 6.0 * t * t))));
        l.step(FRAME);
    }
}

/// It hides from the pointer; but whoever goes for its face, slowly or quickly, and clicks when they are there, or after a
/// moment's hesitation, finds it still there and gets it out. Not once does the click land in the window behind.
#[test]
fn whoever_goes_for_its_face_finds_it() {
    let mut l = Life::new(at(0, 15, 0));
    let mut r = Rng::new(11);
    let mut missed = vec![];
    for i in 0..54u64 {
        let (side, size) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2 % 3) as u8);
        hidden(&mut l, side, size, i);
        let (edge, u) = (if side > 0.0 { DESK.w } else { 0.0 }, l.p.unit());
        let (secs, waits) = (*r.pick(&[0.3, 0.5, 0.8, 1.2, 2.5]), *r.pick(&[0.02, 0.1, 0.25, 0.5, 0.9, 1.25, 1.6, 1.85]));
        // From five or six hundred pixels away to near its face; and there to anything of it that is well to be seen.
        let from = Vec2::new(edge - side * r.range(500.0, 600.0), l.p.spot.y - r.range(-0.5, 4.0) * u);
        let by = Vec2::new(edge - side * 2.6 * u, l.p.spot.y - r.range(0.6, 1.8) * u);
        hand(&mut l, from, by, secs * 0.6);
        let (low, rim) = (l.p.spot.y - 0.75 * u, (0.06 * u) as usize);
        let f = l.p.frame();
        let (w, h, at) = (f.body.w, f.body.h, Vec2::new(f.x as f32, f.y as f32));
        let shows = |x: usize, y: usize| f.body.px[y * w + x][3] > 200;
        let all: Vec<Vec2> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|&(x, y)| x >= rim && y >= rim && x + rim < w && y + rim < h && [(0, 0), (rim, 0), (0, rim)].iter().all(|d| shows(x - d.0, y - d.1) && shows(x + d.0, y + d.1)))
            .map(|(x, y)| at + Vec2::new(x as f32 + 0.5, y as f32 + 0.5)).filter(|q| q.y < low).collect();
        let q = *r.pick(&all);
        hand(&mut l, by, q, secs * 0.4);
        for k in 0..(waits * 60.0) as usize {
            l.step(FRAME);
            if k % 4 == 0 {
                l.p.frame();
            }
        }
        // Windows gives a click to whoever has painted something there, and be it all but nothing.
        let f = l.p.frame();
        let there = Vec2::new(q.x - f.x as f32, q.y - f.y as f32);
        let painted = f.body.px[there.y as usize * f.body.w + there.x as usize][3] > 0;
        let took = l.p.pointer(Pointer::Down(q)) && painted;
        for _ in 0..5 {
            l.step(FRAME);
        }
        l.p.pointer(Pointer::Up(q));
        l.go(1.5);
        if !took || l.p.memory.edge != 0 || l.p.keep(l.p.spot).distance(l.p.spot) > 1.0 {
            missed.push((i, secs, waits, took));
        }
    }
    assert!(missed.is_empty(), "{} of 54 clicks go past it (number, seconds to get there, seconds until the click, taken): {missed:?}", missed.len());
}

/// How far onto the screen anything of it is to be seen (pixels), and the rows between which that is.
fn shows(l: &mut Life, side: f32) -> (f32, [f32; 2]) {
    let f = l.p.frame();
    let (w, edge) = (f.body.w, if side > 0.0 { DESK.w } else { 0.0 });
    let all: Vec<Vec2> = (0..f.body.px.len()).filter(|i| f.body.px[*i][3] > 200).map(|i| Vec2::new((f.x + (i % w) as i32) as f32, (f.y + (i / w) as i32) as f32)).collect();
    let far = all.iter().fold(0.0f32, |a, q| a.max(side * (edge - q.x)));
    (far, [all.iter().fold(f32::MAX, |a, q| a.min(q.y)), all.iter().fold(0.0f32, |a, q| a.max(q.y))])
}

/// Now and then it leans out with both eyes, to see what is going on. At any moment of that somebody sees it, goes there and clicks: at
/// the middle of what they have seen, or (`any`) a moment later at anything of its head. None: it has not leaned out. Else how long all
/// that took them, and whether it got it out.
fn sets_out(l: &mut Life, r: &mut Rng, i: u64, any: bool) -> Option<(f32, f32, bool)> {
    let (side, size) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2 % 3) as u8);
    hidden(l, side, size, 100 + i);
    let u = l.p.unit();
    // Until it leans out; and then at any moment of that, up to the last.
    let leans = (0..60 * 20).any(|k| {
        l.step(FRAME);
        k % 3 == 0 && shows(l, side).0 > 0.9 * u
    });
    l.go(r.range(0.0, 2.4) as f64);
    let (far, [top, low]) = shows(l, side);
    if !leans || far < 0.8 * u {
        return None;
    }
    let edge = if side > 0.0 { DESK.w } else { 0.0 };
    let q = if any {
        let (rim, chin) = ((0.08 * u) as usize, l.p.spot.y - 0.9 * u);
        let f = l.p.frame();
        let shows = |x: usize, y: usize| f.body.px[y * f.body.w + x][3] > 200;
        let all: Vec<Vec2> = (rim..f.body.h - rim).flat_map(|y| (rim..f.body.w - rim).map(move |x| (x, y)))
            .filter(|&(x, y)| [(0, 0), (rim, 0), (0, rim)].iter().all(|d| shows(x - d.0, y - d.1) && shows(x + d.0, y + d.1)))
            .map(|(x, y)| Vec2::new((f.x + x as i32) as f32 + 0.5, (f.y + y as i32) as f32 + 0.5)).filter(|q| q.y < chin).collect();
        *r.pick(&all)
    } else {
        Vec2::new(edge - side * 0.5 * far, top + 0.36 * (low - top))
    };
    let (secs, waits) = (*r.pick(&[0.2, 0.35, 0.6, 1.0]), if any { *r.pick(&[0.02, 0.1, 0.25, 0.5]) } else { *r.pick(&[0.02, 0.1, 0.5, 1.6]) });
    for _ in 0..if any { r.range(0.0, 18.0) as usize } else { 0 } {
        l.step(FRAME);
    }
    let from = Vec2::new(edge - side * r.range(500.0, 700.0), l.p.spot.y - r.range(0.5, 2.5) * u);
    hand(l, from, q, secs);
    for k in 0..(waits * 60.0) as usize {
        l.step(FRAME);
        if k % 4 == 0 {
            l.p.frame();
        }
    }
    let f = l.p.frame();
    let there = Vec2::new(q.x - f.x as f32, q.y - f.y as f32);
    let painted = there.x >= 0.0 && (there.x as usize) < f.body.w && f.body.px[there.y as usize * f.body.w + there.x as usize][3] > 0;
    let took = l.p.pointer(Pointer::Down(q)) && painted;
    for _ in 0..5 {
        l.step(FRAME);
    }
    l.p.pointer(Pointer::Up(q));
    l.go(1.5);
    Some((secs, waits, took && l.p.memory.edge == 0))
}
/// Whoever sets out for it finds it, also when it was just about to draw back.
#[test]
fn whoever_sets_out_while_it_leans_out_finds_it() {
    let (mut l, mut r) = (Life::new(at(0, 15, 0)), Rng::new(23));
    let all: Vec<_> = (0..36).filter_map(|i| sets_out(&mut l, &mut r, i, false).map(|s| (i, s))).collect();
    let missed: Vec<_> = all.iter().filter(|s| !s.1.2).collect();
    assert!(all.len() > 20, "it has leaned out only {} times", all.len());
    assert!(missed.is_empty(), "{} of {} clicks go past it (number, seconds to get there, seconds until the click): {missed:?}", missed.len(), all.len());
}
/// Its eye, its beak, its cheek: what they saw as they set out counts, also when it has drawn back from there meanwhile.
#[test]
fn it_does_not_draw_back_from_under_a_hand() {
    let (mut l, mut r) = (Life::new(at(0, 15, 0)), Rng::new(5));
    let all: Vec<_> = (0..80).filter_map(|i| sets_out(&mut l, &mut r, i, true).map(|s| (i, s))).collect();
    let missed: Vec<_> = all.iter().filter(|s| !s.1.2).collect();
    assert!(all.len() > 45, "it has leaned out only {} times", all.len());
    assert!(missed.is_empty(), "{} of {} clicks go past it (number, seconds to get there, seconds until the click): {missed:?}", missed.len(), all.len());
}
/// But whoever has been busy at that edge for a while means what is there: as soon as it has drawn back that is all theirs again.
#[test]
fn it_draws_back_from_a_scroll_bar() {
    let mut l = Life::new(at(0, 15, 0));
    let mut times = 0;
    for i in 0..6u64 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        hidden(&mut l, side, (i / 2) as u8, 40 + i);
        let u = l.p.unit();
        l.p.pointer(Pointer::Move(Vec2::new(if side > 0.0 { DESK.w - 9.0 } else { 9.0 }, l.p.spot.y - 4.5 * u)));
        l.go(1.5);
        // (All but nothing is painted around what is small, always.)
        let thin = |l: &mut Life| l.p.frame().body.px.iter().filter(|p| p[3] == 1).count();
        let (rim, mut out) = (thin(&mut l), false);
        for _ in 0..60 * 14 {
            l.step(FRAME);
            let far = shows(&mut l, side).0;
            if out && far < 0.8 * u {
                let now = thin(&mut l);
                assert!(now < 2 * rim + 200, "size {}, side {side}: it still catches clicks at {now} places where it was, {rim} before", i / 2);
                times += 1;
                break;
            }
            out |= far > 0.9 * u;
        }
    }
    assert!(times > 3, "it has leaned out only {times} times");
}

/// Where it was a moment ago a click is still meant for it. But not for long: then that place belongs to the window behind.
#[test]
fn its_place_is_free_again_soon_after_it_has_hidden() {
    let mut l = Life::new(at(0, 15, 0));
    for i in 0..6u64 {
        let (side, size) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as u8);
        hidden(&mut l, side, size, i);
        let face = Vec2::new((if side > 0.0 { DESK.w } else { 0.0 }) - side * 0.4 * l.p.unit(), l.p.spot.y - 1.1 * l.p.unit());
        hand(&mut l, Vec2::new(960.0, 300.0), face, 0.8);
        // Painted so thinly that nobody sees it: a few pixels around what is small, and for a while all of the place.
        let thin = |l: &mut Life| l.p.frame().body.px.iter().filter(|p| p[3] == 1).count();
        let rim = thin(&mut l);
        let caught: Vec<f64> = (1..=160).filter(|k| {
            l.step(FRAME);
            k % 5 == 0 && thin(&mut l) > 2 * rim + 200
        }).map(|k| k as f64 * FRAME).collect();
        let (from, to) = (caught.first().copied().unwrap_or(9.0), caught.last().copied().unwrap_or(0.0));
        assert!((0.7..1.6).contains(&from) && (1.0..1.3).contains(&(to - from)), "size {size}, side {side}: it catches clicks from {from:.2} to {to:.2} s after somebody has come");
        assert!(l.p.memory.edge == side as i8, "size {size}, side {side}: it has come out by itself");
    }
}

/// People drag the scroll bar of a window that fills the screen: past its face, again and again, and sometimes they stop
/// beside it. That is no game: it does not leap onto their page.
#[test]
fn a_scroll_bar_is_no_game() {
    let mut l = Life::new(at(0, 15, 0));
    for (i, side) in [1.0, -1.0, 1.0].into_iter().enumerate() {
        hidden(&mut l, side, i as u8, i as u64);
        let (x, y) = (if side > 0.0 { DESK.w - 9.0 } else { 9.0 }, l.p.spot.y);
        hand(&mut l, Vec2::new(960.0, 300.0), Vec2::new(x, 160.0), 0.6);
        l.go(1.5);
        let mut at = 160.0;
        for k in 0..12 {
            let to = [y + 80.0, 200.0, y - 1.1 * l.p.unit(), 120.0][k % 4].min(1030.0);
            hand(&mut l, Vec2::new(x, at), Vec2::new(x, to), 0.8);
            at = to;
            l.go([0.4, 1.0, 2.5, 3.0][k % 4]);
            assert!(l.p.memory.edge == side as i8 && l.p.doing() == "edge", "pass {k}: {:?}", l.did);
            assert!(l.p.keep(l.p.spot).distance(l.p.spot) > 0.5 * l.p.unit(), "pass {k}: it has come out");
        }
    }
}

/// They have dragged that scroll bar, and now they do mean it: the pointer is on its face all at once (a finger on a touch pad, a
/// pen), and a sixteenth of a second later they click. It comes out, whatever it was just about to do.
#[test]
fn after_a_scroll_bar_a_click_on_its_face_counts() {
    let mut l = Life::new(at(0, 15, 0));
    let mut r = Rng::new(5);
    let mut missed = vec![];
    for i in 0..120u64 {
        let (side, size) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2 % 3) as u8);
        hidden(&mut l, side, size, i);
        let (x, u) = (if side > 0.0 { DESK.w - 6.0 } else { 6.0 }, l.p.unit());
        for _ in 0..3 {
            let (a, b) = (l.p.spot.y - 2.9 * u, l.p.spot.y + 0.6 * u);
            l.p.pointer(Pointer::Move(Vec2::new(x, a)));
            l.go(0.4);
            hand(&mut l, Vec2::new(x, a), Vec2::new(x, b), 0.8);
            l.p.pointer(Pointer::Move(Vec2::new(960.0, 1068.0)));
            l.go(3.0 * r.range(0.3, 1.2) as f64);
        }
        let q = Vec2::new((if side > 0.0 { DESK.w } else { 0.0 }) - side * 0.33 * u, l.p.spot.y - 1.15 * u);
        l.p.pointer(Pointer::Move(q));
        for _ in 0..4 {
            l.step(FRAME);
        }
        l.p.frame();
        let took = l.p.pointer(Pointer::Down(q));
        for _ in 0..4 {
            l.step(FRAME);
        }
        l.p.pointer(Pointer::Up(q));
        l.go(2.5);
        if !took || l.p.memory.edge != 0 || l.p.keep(l.p.spot).distance(l.p.spot) > 1.0 {
            missed.push((i, took, l.p.memory.edge, l.p.doing()));
        }
    }
    assert!(missed.is_empty(), "{} of 120 clicks do not get it out: {missed:?}", missed.len());
}

/// Pulled hard enough it comes along, out of its hiding place.
#[test]
fn it_can_be_pulled_out() {
    let mut l = Life::new(at(0, 15, 0));
    for (with, x) in [("left", 50.0), ("right", 1870.0)] {
        play(&mut l, "edge", with, x, 1);
        l.go(4.0);
        let q = target(&mut l.p, DESK);
        assert!(l.p.pointer(Pointer::Down(q)));
        let side = if with == "left" { 1.0 } else { -1.0 };
        for i in 1..=60 {
            l.p.pointer(Pointer::Move(q + Vec2::new(side * 6.0 * i as f32, -2.0 * i as f32)));
            l.step(FRAME);
        }
        assert_eq!(l.p.doing(), "carry", "{with}");
        l.p.pointer(Pointer::Lost);
        l.go(4.0);
        assert_ne!(l.p.doing(), "edge", "{with}: put down at {}", l.p.spot);
    }
}

/// On a phone it always stands near an edge. Whoever lifts it there and lets it go, thumbs go aside on their way up, does not send
/// it off the screen: it comes down with all of it on that. Whoever carries it to the edge does.
#[test]
fn on_a_narrow_screen_it_hides_only_when_it_is_carried_to_the_edge() {
    // Where the hand takes hold of it, how far to the right and up it goes (duck units), and for how many pictures it waits then;
    // and does it hide?
    let hand = |l: &mut Life, from: Vec2, by: Vec2, hold: usize| {
        let u = l.p.unit();
        l.p.frame();
        let from = l.p.spot + from * u;
        assert!(l.p.pointer(Pointer::Down(from)), "nothing there to take hold of");
        let to = from + Vec2::new(by.x, -by.y) * u;
        for i in 1..=48 {
            l.p.pointer(Pointer::Move(from.lerp(to, i as f32 / 48.0)));
            l.step(1.0 / 60.0);
        }
        for _ in 0..hold { l.step(1.0 / 60.0) }
        assert_eq!(l.p.doing(), "carry");
        l.p.pointer(Pointer::Up(to));
        l.go(2.5);
        l.p.doing() == "edge"
    };
    // A phone of this width (duck units), standing there so far from its right edge.
    let phone = |wide: f32, off: f32| {
        let mut l = Life::new(at(0, 15, 0));
        play(&mut l, "idle", "", 900.0, 1);
        let u = l.p.unit();
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w: wide * u, h: 1000.0, scale: 1.0 }];
        (l.p.spot, l.p.home) = (Vec2::new((wide - off) * u, 800.0), Vec2::new((wide - off) * u, 800.0));
        l.go(1.0);
        l
    };
    let mut bad = vec![];
    for wide in [2.95, 3.03, 3.10] {
        assert_eq!(edge::near(&phone(wide, 1.03).p), Some(1.0));
        for (k, up) in [0.5, 1.1, 1.6].into_iter().enumerate() {
            // By its belly, its face, a wing: as far aside as thumbs go, and further.
            for (i, (right, high)) in [(0.0, 1.16), (0.08, 1.16), (0.16, 1.16), (0.17, 1.95), (0.20, 1.95), (0.30, 1.95), (0.36, 2.30), (-0.30, 1.95)].into_iter().enumerate() {
                let mut l = phone(wide, 1.03);
                let hold = [1, 9, 13, 24, 57][(i + k) % 5];
                let from = Vec2::new(if k == 1 { 0.3 } else { 0.0 }, -up);
                let what = format!("{wide} wide, held at {from}, carried by {right} and up {high}, let go after {hold} pictures");
                if hand(&mut l, from, Vec2::new(right, high), hold) { bad.push(format!("{what}: it hides")) }
                l.go(1.0);
                if l.p.keep(l.p.spot).distance(l.p.spot) > 1.0 { bad.push(format!("{what}: it stands at {}", l.p.spot)) }
            }
            // To the edge, from where it stands and from the middle of the screen; off that again, it hides there once more.
            for (off, right) in [(1.03, 0.62), (1.03, 0.80), (wide / 2.0, wide / 2.0 - 0.4)] {
                let mut l = phone(wide, off);
                if !hand(&mut l, Vec2::new(0.0, -up), Vec2::new(right, 0.93), 20) { bad.push(format!("{wide} wide, from {off} by {right}: it does not hide, at {}", l.p.spot)) }
                if up < 1.0 && !hand(&mut l, Vec2::new(0.0, -0.8), Vec2::new(0.0, 1.16), 24) { bad.push(format!("{wide} wide, lifted off the edge by {right}: it does not go back")) }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Put down at an outer edge it hides there. Between two screens there is nothing to hide behind.
#[test]
fn it_hides_where_it_is_put_down_if_that_is_an_edge() {
    let mut l = Life::new(at(0, 15, 0));
    let screens = [LEFT_ONE, RIGHT_ONE];
    for (x, y, hides) in [(30.0, 700.0, Some(-1.0)), (3500.0, 700.0, Some(1.0)), (1560.0, 700.0, None), (1650.0, 700.0, None), (800.0, 700.0, None)] {
        play(&mut l, "idle", "", 900.0, 1);
        l.p.areas = screens.to_vec();
        l.p.come_home();
        let q = l.belly();
        assert!(l.p.pointer(Pointer::Down(q)));
        for i in 1..=30 {
            l.p.pointer(Pointer::Move(q.lerp(Vec2::new(x, y), i as f32 / 30.0)));
            l.step(FRAME);
        }
        l.go(1.5);
        assert_eq!(l.p.doing(), "carry");
        l.p.pointer(Pointer::Up(Vec2::new(x, y)));
        l.go(3.0);
        assert_eq!(l.p.doing() == "edge", hides.is_some(), "put down at {x}: it does {}", l.p.doing());
        assert!(l.p.keep(l.p.home).distance(l.p.home) < 0.01, "put down at {x}: it lives off the screen, at {}", l.p.home);
        l.p.pointer(Pointer::Away);
        l.go(3.0);
        assert_eq!(l.p.doing() == "edge", hides.is_some(), "a while after: it does {}", l.p.doing());
    }
    // The upper screen begins further to the right: beside it there is an edge, below it there is none.
    l.p.areas = vec![Area { x: 0.0, y: 1000.0, w: 1920.0, h: 1000.0, scale: 1.0 }, Area { x: 1920.0, y: 0.0, w: 1920.0, h: 1000.0, scale: 1.0 }];
    l.p.spot = Vec2::new(1890.0, 1900.0);
    assert_eq!(edge::near(&l.p), Some(1.0));
    l.p.spot = Vec2::new(1890.0, 1150.0);
    assert_eq!(edge::near(&l.p), None);
}

/// Carried from one screen to another that shows everything larger, or smaller, it takes on its other size once. A hand trembles: held on the
/// line between the two, or halfway over the taskbar that lies there, it does not swell and shrink with that.
#[test]
fn between_two_screens_it_changes_its_size_once() {
    let beside = [LEFT_ONE, RIGHT_ONE];
    let below = [Area { h: 860.0, ..LEFT_ONE }, Area { y: 900.0, ..LEFT_ONE }];
    for (screens, line, way) in [(beside, Vec2::new(1600.0, 600.0), Vec2::X), (below, Vec2::new(800.0, 880.0), Vec2::Y)] {
        for scales in [[1.0, 1.5], [1.5, 1.0]] {
            let mut l = Life::new(at(0, 15, 0));
            play(&mut l, "idle", "", 900.0, 1);
            l.p.areas = [0, 1].map(|i| Area { scale: scales[i], ..screens[i] }).to_vec();
            (l.p.spot, l.p.home) = (Vec2::new(700.0, 500.0), Vec2::new(700.0, 500.0));
            l.p.come_home();
            let q = l.belly();
            assert!(l.p.pointer(Pointer::Down(q)));
            // Slowly there; right on the line for two seconds, two pixels to and fro; and on.
            let hand = |i: usize| match i {
                0..240 => q.lerp(line, i as f32 / 240.0),
                240..360 => line + way * if i / 4 % 2 == 0 { -2.0 } else { 2.0 },
                _ => line + way * (i - 360) as f32,
            };
            let sizes: Vec<f32> = (0..500).map(|i| {
                l.p.pointer(Pointer::Move(hand(i)));
                l.step(FRAME);
                l.p.unit()
            }).collect();
            assert_eq!(l.p.doing(), "carry");
            let turns = sizes.windows(2).filter(|w| (w[0] < 125.0) != (w[1] < 125.0)).count();
            assert_eq!(turns, 1, "from {} to {}, going {way}: so often it changes its size", scales[0], scales[1]);
            // As long as the hand trembles there, it stays as large as it was.
            let still = &sizes[245..360];
            let (low, high) = still.iter().fold((f32::MAX, 0.0f32), |a, u| (a.0.min(*u), a.1.max(*u)));
            assert!(high - low < 1.0, "from {} to {}, going {way}: held there it is between {low} and {high}", scales[0], scales[1]);
        }
    }
}

/// Behind the edge it is still the same duck: it goes to bed, eats, and speaks at most once.
#[test]
fn whoever_hides_can_still_be_called() {
    let mut l = Life::new(at(0, 15, 0));
    play(&mut l, "edge", "right", 1870.0, 1);
    l.p.now = at(0, 22, 29);
    l.now = at(0, 22, 29);
    l.p.world = there(30.0);
    // It comes out to yawn first, and then to go to bed.
    l.go(240.0);
    assert!(l.p.asleep(), "it is past its bedtime, and it does {}", l.p.doing());
    assert_eq!(l.p.keep(l.p.spot), l.p.spot);

    let mut spoke = 0;
    for seed in 0..6 {
        play(&mut l, "edge", if seed % 2 == 0 { "left" } else { "right" }, if seed % 2 == 0 { 50.0 } else { 1870.0 }, 1);
        l.p.rng = Rng::new(seed);
        l.p.world = there(2.0);
        l.go(90.0);
        assert_eq!(l.p.doing(), "edge");
        assert!(l.said.len() <= 1, "it chatters: {:?}", l.said);
        spoke += l.said.len();
        // Nobody is told anything while they write or watch a film.
        play(&mut l, "edge", "right", 1870.0, 1);
        l.p.rng = Rng::new(seed);
        l.p.world = World { quiet: 0.0, typing: seed % 2 == 0, hush: seed % 2 == 1 };
        l.go(60.0);
        assert_eq!(l.said.len(), 0, "{:?}", l.said);
    }
    assert!(spoke > 0, "it never says a word");
}

/// Hatched, it goes where the pointer goes, stands beside it, and sits down after half a minute.
#[test]
fn it_goes_after_the_pointer_until_it_is_tired() {
    let mut l = Life::new(at(0, 15, 0));
    let mut runs = 0;
    for seed in 0..4 {
        play(&mut l, "follow", "", 700.0, 1);
        l.p.rng = Rng::new(seed);
        let places = [850.0, 1500.0, 1480.0, 500.0, 520.0, 1000.0];
        let mut hand = Vec2::new(850.0, 700.0);
        let (mut t, mut still, mut last) = (0.0, 0.0, l.p.spot);
        while l.p.doing() == "follow" {
            let to = Vec2::new(places[(t / 5.0) as usize % places.len()], 720.0);
            // Six pixels in a sixtieth of a second: a hand that takes its time.
            let was = hand;
            hand += (to - hand).clamp_length_max(6.0);
            still = if hand == was { still + FRAME } else { 0.0 };
            l.p.pointer(Pointer::Move(hand));
            l.step(FRAME);
            t += FRAME;
            let away = (l.p.spot.x - hand.x).abs() / l.p.unit();
            if still > 3.9 && t < 20.0 {
                assert!((1.0..3.5).contains(&away), "seed {seed}: {away} units beside the pointer after {t} s");
            }
            assert!((l.p.spot.y - 900.0).abs() < 100.0 && l.p.keep(l.p.spot) == l.p.spot);
            runs += (l.p.spot.distance(last) > 2.5) as u32;
            last = l.p.spot;
            assert!(t < 40.0, "seed {seed}: it never gets tired");
        }
        assert!(t > 20.0, "seed {seed}: tired after {t} s");
    }
    assert!(runs > 100, "it never runs");
}

/// Nobody can keep up with a pointer that is flung to and fro: it stands and watches. And without any it does not wait long.
#[test]
fn it_only_watches_a_pointer_that_is_too_quick() {
    let mut l = Life::new(at(0, 15, 0));
    play(&mut l, "follow", "", 900.0, 1);
    let start = l.p.spot;
    for i in 0..60 * 12 {
        let t = i as f32 * FRAME as f32;
        l.p.pointer(Pointer::Move(Vec2::new(900.0 + 800.0 * (t * 5.0).sin(), 500.0 + 300.0 * (t * 5.0).cos())));
        l.step(FRAME);
    }
    assert!(l.p.spot.distance(start) < 0.5 * l.p.unit(), "it went from {start} to {}", l.p.spot);
    play(&mut l, "follow", "", 900.0, 1);
    l.p.pointer(Pointer::Lost);
    l.go(6.0);
    assert!(l.p.doing() == "follow" || l.p.doing() == "idle");
}
