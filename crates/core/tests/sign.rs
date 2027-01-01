//! The wooden sign: it holds it up as long as people are away and tells them about it, whatever comes in between finds
//! its wings free, and its picture can be sent to anybody.
mod common;
use common::*;
use gaga_core::acts::by_name;
use gaga_core::acts::sign::{CHOICES, LEAVING, NEW_YEAR};
use gaga_core::canvas::Canvas;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::lines::{lines, Say, ALL as ALL_SAYS};
use gaga_core::look;
use gaga_core::memory::Memory;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Ask, Pointer, World};
use gaga_core::portrait::Copied;
use gaga_core::soft::Node;

const LUNCH: u32 = 0;
const HOME: u32 = 5;
const THANKS: u32 = 7;
const YEAR: u32 = NEW_YEAR as u32;

/// Does the menu offer to put it away?
fn up(l: &mut Life) -> bool {
    choices(&l.p.menu()).iter().any(|c| c.0 == id::SIGN_DOWN)
}

/// Which one the menu has ticked.
fn which(l: &mut Life) -> Option<u32> {
    fn ticked(items: &[Item]) -> Option<u32> {
        items.iter().find_map(|i| match i {
            Item::Do { id, ticked: true, .. } if (id::SIGN..id::SIGN + CHOICES as u32).contains(id) => Some(*id - id::SIGN),
            Item::Sub { items, .. } => ticked(items),
            _ => None,
        })
    }
    ticked(&l.p.menu())
}

/// It has taken out this sign and stands there with it.
fn holds(l: &mut Life, sign: u32) {
    l.again(at(0, 12, 0), None);
    l.go(2.0);
    l.p.command(id::SIGN + sign);
    l.go(9.0);
    assert!(l.p.doing() == "sign" && up(l), "it does {}", l.p.doing());
    assert!(l.p.how().contains('牌'), "{}", l.p.how());
    l.forget();
}

/// Nobody touches the computer for so long.
fn alone(l: &mut Life, minutes: f64) {
    for i in 1..=(minutes * 12.0) as i32 {
        l.p.world = there(i as f32 * 5.0);
        l.step(5.0);
    }
}

fn says(l: &Life, s: Say) -> bool {
    l.said.iter().any(|(_, w)| lines(s).iter().any(|(t, _)| if t.contains('%') { t.split('%').all(|p| w.contains(p)) } else { w == t }))
}

#[test]
fn it_stands_in_for_people_and_tells_them_about_it_once() {
    let mut l = Life::new(at(0, 12, 0));
    let mut times = 0;
    for sign in (0..LEAVING as u32).cycle().take(12) {
        holds(&mut l, sign);
        alone(&mut l, 47.0);
        assert!(up(&mut l) && l.said.is_empty(), "alone it said {:?}", l.said);
        l.p.world = there(1.0);
        l.go(10.0);
        assert!(!up(&mut l), "it still holds it");
        assert!(says(&l, Say::Held) && l.said.len() == 1, "{:?}", l.said);
        assert!(!l.did("hello"), "it greets them as well: {:?}", l.did);
        let said = &l.said[0].1;
        times += said.contains("分钟") as u32;
        assert!(!said.contains("分钟") || said.contains("47分钟"), "{said}");
        // They leave again: there is nothing more to tell about the sign.
        l.forget();
        alone(&mut l, 20.0);
        l.p.world = there(1.0);
        l.go(10.0);
        assert!(!says(&l, Say::Held), "{:?}", l.said);
    }
    assert!(times > 2, "only {times} times it told how long");
}

/// Who only fetched a coffee is asked, once, and it goes on holding it.
#[test]
fn it_asks_whoever_is_back_soon() {
    let mut l = Life::new(at(0, 12, 0));
    holds(&mut l, LUNCH);
    alone(&mut l, 5.0);
    l.p.world = there(1.0);
    l.go(10.0);
    assert!(says(&l, Say::SignBack) && up(&mut l), "{:?}", l.said);
    l.forget();
    alone(&mut l, 5.0);
    l.p.world = there(1.0);
    l.go(10.0);
    assert!(l.said.is_empty() && up(&mut l), "{:?}", l.said);
}

/// Not a word while they write to somebody; it tells them when they have finished.
#[test]
fn it_waits_until_they_have_finished_typing() {
    let mut l = Life::new(at(0, 12, 0));
    holds(&mut l, LUNCH);
    alone(&mut l, 30.0);
    l.p.world = gaga_core::pet::World { typing: true, ..there(0.0) };
    l.go(30.0);
    assert!(l.said.is_empty() && up(&mut l), "{:?}", l.said);
    l.p.world = there(1.0);
    l.go(10.0);
    assert!(says(&l, Say::Held) && !up(&mut l), "{:?}", l.said);
}

/// Fingers close on its belly for a moment; or they lift it off the desktop and put it down again.
fn cut_in(l: &mut Life, lift: bool) {
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of");
    l.step(0.05);
    let up = Vec2::new(60.0, -260.0);
    for i in 1..=20 {
        if lift {
            l.p.pointer(Pointer::Move(q + up * (i as f32 / 20.0).min(1.0)));
        }
        l.step(if lift { 0.04 } else { 0.005 });
    }
    assert!(!lift || l.did("carry"), "it stays on the ground: {:?}", l.did);
    l.p.pointer(Pointer::Up(if lift { q + up } else { q }));
}

/// Whoever touches it while it puts its sign away has not thought better of it.
#[test]
fn put_away_is_put_away() {
    let mut l = Life::new(at(0, 12, 0));
    for (i, lift) in (0..17).flat_map(|i| [(i, false), (i, true)]) {
        holds(&mut l, LUNCH);
        l.p.command(id::SIGN_DOWN);
        (0..i).for_each(|_| l.step(0.1));
        cut_in(&mut l, lift);
        l.go(8.0);
        let when = i as f32 * 0.1;
        assert!(!up(&mut l) && l.p.doing() != "sign", "touched after {when} s it holds the sign again: {:?}", l.did);
        l.go(20.0);
        assert!(!up(&mut l), "touched after {when} s it takes the sign out again: {:?}", l.did);
    }
}

/// The program is double-clicked once more, or it is told to hide, while it puts its sign away: that is put away all the same.
#[test]
fn whatever_they_want_next_the_sign_goes() {
    let mut l = Life::new(at(0, 12, 0));
    for (i, next) in (1..34).flat_map(|i| [(i, id::SHOW), (i, id::HIDE)]) {
        holds(&mut l, LUNCH);
        l.p.command(id::SIGN_DOWN);
        (0..i).for_each(|_| l.step(0.05));
        l.p.command(next);
        l.go(4.0);
        if next == id::HIDE {
            l.p.command(id::SHOW);
        }
        l.go(8.0);
        assert!(!up(&mut l) && l.p.doing() != "sign", "{next} chosen {:.2} s after that, and it holds the sign again: {:?}", i as f32 * 0.05, l.did);
    }
}

/// What they have chosen begins when its wings are free, whoever touches it before that. It happens once.
#[test]
fn a_finger_does_not_make_it_forget_what_they_have_chosen() {
    let mut l = Life::new(at(0, 12, 0));
    for (what, doing) in [(id::EAT, "feed"), (id::ROPE, "rope"), (id::CATCH, "catch"), (id::DO, "gym"), (id::SIT, "sit"), (id::QUIET, "brood")].into_iter().filter(|w| offered(w.0)) {
        for (i, lift) in (0..4).flat_map(|i| [(i, false), (i, true)]) {
            holds(&mut l, LUNCH);
            l.p.command(what);
            (0..=i * 3).for_each(|_| l.step(0.06));
            let early = !l.did(doing);
            cut_in(&mut l, lift);
            assert!(early, "{what} has begun already: {:?}", l.did);
            l.go(9.0);
            assert!(l.did(doing) && !up(&mut l), "{what}, touched after {i}: {:?}", l.did);
            if what == id::EAT {
                l.go(60.0);
                assert_eq!(l.did.iter().filter(|d| d.1 == doing).count(), 1, "{:?}", l.did);
            }
        }
    }
}

/// Another one is chosen while it is just putting this one away; and somebody touches it then, too.
#[test]
fn another_sign_comes_after_the_one_that_goes() {
    let mut l = Life::new(at(0, 12, 0));
    for (i, finger) in (0..15).flat_map(|i| [(i, false), (i, true)]) {
        holds(&mut l, LUNCH);
        l.p.command(id::SIGN_DOWN);
        (0..i).for_each(|_| l.step(0.1));
        l.p.command(id::SIGN + THANKS);
        if finger {
            l.step(0.1);
            cut_in(&mut l, false);
        }
        l.go(12.0);
        assert!(up(&mut l) && which(&mut l) == Some(THANKS), "after {i}, touched {finger}: it holds {:?}, {:?}", which(&mut l), l.did);
    }
}

/// Told to hide, and called back while it still waves: it stays.
#[test]
fn called_back_at_once_it_does_not_hide() {
    let mut l = Life::new(at(0, 12, 0));
    for i in 0..8 {
        holds(&mut l, LUNCH);
        l.p.command(id::HIDE);
        (0..=i).for_each(|_| l.step(0.05));
        assert!(!l.asked.contains(&Ask::Hide));
        l.p.command(id::SHOW);
        l.go(8.0);
        assert!(!l.asked.contains(&Ask::Hide), "called back after {} s it hides: {:?}", i as f32 * 0.05, l.did);
    }
}

#[test]
fn whatever_comes_finds_its_wings_free() {
    let mut l = Life::new(at(0, 12, 0));
    for (what, doing) in [(id::EAT, "feed"), (id::ROPE, "rope"), (id::CATCH, "catch"), (id::DO, "gym"), (id::SIT, "sit"), (id::BED, "sleep"), (id::EVENING, "sleep"), (id::SIGN_DOWN, "idle")].into_iter().filter(|w| offered(w.0)) {
        holds(&mut l, LUNCH);
        l.p.command(what);
        l.go(3.0);
        assert!(l.did(doing), "{what}: {:?}", l.did);
        assert!(!up(&mut l), "{what}: it still holds it");
        if what == id::BED || what == id::EVENING {
            l.go(BED);
            assert!(l.p.asleep());
        }
        // Put away is put away.
        l.go(60.0);
        assert!(!up(&mut l), "{what}: the sign is back, it does {}", l.p.doing());
    }
    // No heart left: it sits down in the rain, and goes.
    holds(&mut l, THANKS);
    l.p.mood.set(0.0);
    l.go(3.0);
    assert!(l.p.doing() == "gloom" && !up(&mut l), "it does {}", l.p.doing());
    holds(&mut l, LUNCH);
    l.leaves();
    assert!(!up(&mut l));
}

/// The time machine leaves everything as it was: also the sign that it had to put away to sleep, or in the rain. Not one that
/// people have had it put away meanwhile.
#[test]
fn back_to_now_it_holds_up_its_sign_again() {
    let mut l = Life::new(at(0, 12, 0));
    for (hours, wait) in [(&[id::EVENING][..], 6.0), (&[id::EVENING], 40.0), (&[id::DAYS], 8.0), (&[id::EVE], 20.0), (&[id::HOURS], 5.0), (&[id::MORNING], 5.0), (&[id::EVENING, id::MORNING, id::DAYS], 4.0)] {
        holds(&mut l, THANKS);
        for id in hours {
            l.p.command(*id);
            l.go(wait);
        }
        l.p.command(id::NOW);
        l.go(12.0);
        assert!(up(&mut l) && which(&mut l) == Some(THANKS) && l.p.doing() == "sign", "{hours:?} for {wait} s, and back: {:?}", l.did);
    }
    for (what, then) in [(id::SIGN_DOWN, None), (id::SIGN + LUNCH, Some(LUNCH))] {
        holds(&mut l, THANKS);
        l.p.command(id::HOURS);
        l.go(3.0);
        l.p.command(what);
        l.go(6.0);
        l.p.command(id::EVENING);
        l.go(6.0);
        l.p.command(id::NOW);
        l.go(12.0);
        assert_eq!(which(&mut l), then, "{what}: {:?}", l.did);
    }
}

/// Quiet company and a sign go together: it gets up for that, and sits down on its egg again afterwards.
#[test]
fn it_leaves_its_egg_for_a_sign_and_goes_back() {
    let mut l = Life::new(at(0, 12, 0));
    l.go(2.0);
    l.p.command(id::QUIET + 1);
    l.go(5.0);
    assert_eq!(l.p.doing(), "brood");
    l.p.command(id::SIGN + LUNCH);
    l.go(9.0);
    l.forget();
    alone(&mut l, 20.0);
    assert!(l.p.doing() == "sign" && up(&mut l), "{:?}", l.did);
    l.p.world = there(1.0);
    l.go(10.0);
    assert!(l.p.doing() == "brood" && !up(&mut l) && says(&l, Say::Held), "{:?}, {:?}", l.did, l.said);
    // The other way round: the last word counts.
    l.p.command(id::SIGN + THANKS);
    l.go(9.0);
    assert!(up(&mut l));
    l.p.command(id::QUIET);
    l.go(5.0);
    assert!(l.p.doing() == "brood" && !up(&mut l), "{:?}", l.did);
}

/// At its hour it puts the sign away, yawns and goes to bed; and from there it gets up for one.
#[test]
fn it_is_in_bed_in_time() {
    let mut l = Life::new(at(0, 22, 20));
    l.go(2.0);
    l.p.command(id::SIGN + LUNCH);
    l.go(9.0);
    l.p.world = there(30.0);
    l.quick(500.0, 0.25);
    assert!(up(&mut l) && l.now.hour == 22 && l.now.minute == 28, "it does {} at {}", l.p.doing(), l.now.minute);
    l.quick(600.0, 0.25);
    assert!(l.p.asleep() && l.did.iter().filter(|d| d.1 == "yawn").count() == 3, "{:?}", l.did);
    l.p.command(id::SIGN + LUNCH);
    l.go(40.0);
    assert!(l.p.doing() == "sign" && up(&mut l), "{:?}", l.did);
    l.quick(600.0, 0.25);
    assert!(up(&mut l), "it has gone back to bed at once: {:?}", l.did);
}

#[test]
fn it_goes_at_once_with_the_sign_in_its_wings() {
    let mut l = Life::new(at(0, 12, 0));
    for (what, ask) in [(id::QUIT, Ask::Quit), (id::HIDE, Ask::Hide)] {
        // Also while it is still looking for it, and with something else in its wings.
        for after in [0.25, 0.75, 1.5, 3.0, 4.0, 9.0] {
            l.again(at(0, 12, 0), None);
            l.go(2.0);
            l.p.command(id::SIGN + LUNCH);
            l.go(after);
            l.forget();
            l.p.command(what);
            l.go(2.0);
            assert!(l.asked.contains(&ask), "{ask:?} after {after} s: it does {}", l.p.doing());
        }
        l.p.hidden = true;
        l.go(5.0);
        l.p.command(id::SHOW);
        l.p.hidden = false;
        l.go(5.0);
        assert!(!up(&mut l), "it comes back with the sign");
    }
}

#[test]
fn a_hand_does_not_take_it_away() {
    let mut l = Life::new(at(0, 12, 0));
    holds(&mut l, LUNCH);
    // A pinch, a long pull, a ride.
    for way in [Vec2::ZERO, Vec2::new(60.0, 0.0), Vec2::new(-300.0, -400.0)] {
        let q = l.belly() - Vec2::new(0.0, 0.5 * l.p.unit());
        assert!(l.p.pointer(Pointer::Down(q)));
        for i in 1..=8 {
            l.p.pointer(Pointer::Move(q + way * (i as f32 / 8.0)));
            l.step(0.25);
        }
        l.p.pointer(Pointer::Up(q + way));
        l.go(6.0);
        assert!(up(&mut l) && l.p.doing() == "sign", "after {way}: it does {}", l.p.doing());
    }
    // A film, and a sign chosen from a menu that was opened before.
    l.p.world.hush = true;
    l.go(20.0);
    l.p.world.hush = false;
    l.go(5.0);
    assert!(up(&mut l));
}

/// Takes hold of it there, goes that way within a third of a second, and does not let go.
fn pull(l: &mut Life, q: Vec2, way: Vec2) {
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of");
    for i in 1..=20 {
        l.p.pointer(Pointer::Move(q + way * (i as f32 / 20.0)));
        l.step(1.0 / 60.0);
    }
}

/// The wing in the hand is the one on the board: nothing slips, and nothing trembles.
#[test]
fn it_hangs_by_the_wing_that_holds_the_sign() {
    let mut l = Life::new(at(0, 12, 0));
    for side in [1.0, -1.0] {
        holds(&mut l, LUNCH);
        let wing = look::NODES[Node::WingL as usize].0 * Vec3::new(side, 1.0, 1.0);
        l.p.frame();
        let (q, way) = (l.p.where_is(wing), Vec2::new(side * 40.0, -260.0));
        pull(&mut l, q, way);
        // It kicks at first, and once more after a while.
        for _ in 0..60 * 7 {
            l.step(1.0 / 60.0);
        }
        let gap = l.p.where_is(wing).distance(q + way);
        assert!(l.p.doing() == "carry" && gap < 12.0, "it does {}, {gap} pixels from the hand", l.p.doing());
        for _ in 0..60 {
            let before = l.p.spot;
            l.step(1.0 / 60.0);
            assert!(l.p.spot.distance(before) < 0.3, "it trembles by {}", l.p.spot.distance(before));
        }
        l.p.pointer(Pointer::Up(q + way));
        l.go(4.0);
        assert!(up(&mut l) && l.p.doing() == "sign", "it does {}", l.p.doing());
    }
}

/// Where the pointer is an open hand there is something to take hold of, also at the corners of the board.
#[test]
fn it_can_be_taken_hold_of_wherever_it_is() {
    let mut l = Life::new(at(0, 12, 0));
    holds(&mut l, LUNCH);
    let f = l.p.frame();
    let (from, c) = (Vec2::new(f.x as f32, f.y as f32), f.body.clone());
    let solid = |x: usize, y: usize| (0..9).all(|i| c.px[(y + i / 3 * 4) * c.w + x + i % 3 * 4][3] == 255);
    let spots: Vec<_> = (0..c.h - 9).step_by(13).flat_map(|y| (0..c.w - 9).step_by(13).map(move |x| (x, y))).filter(|q| solid(q.0, q.1)).collect();
    assert!(spots.len() > 120);
    for (x, y) in spots {
        l.p.frame();
        let q = from + Vec2::new(x as f32 + 4.0, y as f32 + 4.0);
        assert!(l.p.pointer(Pointer::Down(q)), "nothing at {x}, {y}");
        l.p.pointer(Pointer::Up(q));
        holds(&mut l, LUNCH);
    }
}

/// Put down at the edge of the screen it slips behind it, but not with a sign that is there to be read.
#[test]
fn it_stays_in_sight_with_a_sign() {
    let mut l = Life::new(at(0, 12, 0));
    for (x, sign) in [(1905.0, false), (1905.0, true), (15.0, true)] {
        holds(&mut l, LUNCH);
        if !sign {
            l.p.command(id::SIGN_DOWN);
            l.go(4.0);
            l.forget();
        }
        let q = l.belly() - Vec2::new(0.0, 0.5 * l.p.unit());
        let way = Vec2::new(x - q.x, -150.0);
        pull(&mut l, q, way);
        l.go(1.0);
        l.p.pointer(Pointer::Up(q + way));
        l.go(5.0);
        assert_eq!(l.did("edge"), !sign, "{:?}", l.did);
        assert!(up(&mut l) == sign && (!sign || l.p.spot.distance(l.p.keep(l.p.spot)) < 1.0), "at {}", l.p.spot);
    }
}

/// Let down on its feet it holds up a mark for itself: about one time in four, never twice in a row, and not for long.
#[test]
fn it_marks_its_landings() {
    let mut l = Life::new(at(0, 12, 0));
    let mut marked = Vec::new();
    for _ in 0..80 {
        l.forget();
        let q = l.belly() - Vec2::new(0.0, 0.5 * l.p.unit());
        // Up, and back to where it was.
        pull(&mut l, q, Vec2::new(0.0, -260.0));
        l.p.pointer(Pointer::Move(q - Vec2::new(0.0, 60.0)));
        l.go(0.5);
        l.p.pointer(Pointer::Up(q - Vec2::new(0.0, 60.0)));
        for _ in 0..60 * 5 {
            l.step(1.0 / 60.0);
        }
        assert!(l.did("carry") && l.did("drop"), "{:?}", l.did);
        let mark = l.did.iter().position(|d| d.1 == "sign");
        if let Some(i) = mark {
            let long = l.did[i + 1].0 - l.did[i].0;
            assert!(long < 1.2, "it holds it up for {long} s");
        }
        marked.push(mark.is_some());
        assert!(!up(&mut l) && l.p.doing() != "sign");
    }
    let n = marked.iter().filter(|m| **m).count();
    assert!((8..=20).contains(&n), "{n} marks for {} landings", marked.len());
    assert!(!marked.windows(2).any(|w| w[0] && w[1]), "twice in a row");
}

/// One after the other, faster than it can take them out: the last one counts.
#[test]
fn people_may_change_their_minds() {
    let mut l = Life::new(at(0, 12, 0));
    let ticked = |l: &mut Life| {
        fn find(items: &[gaga_core::menu::Item], to: &mut Vec<u32>) {
            for i in items {
                match i {
                    gaga_core::menu::Item::Do { id, ticked: true, .. } => to.push(*id),
                    gaga_core::menu::Item::Sub { items, .. } => find(items, to),
                    _ => {}
                }
            }
        }
        let mut all = vec![];
        find(&l.p.menu(), &mut all);
        all.into_iter().filter(|i| (id::SIGN..id::SIGN + CHOICES as u32).contains(i)).collect::<Vec<_>>()
    };
    for gap in [0.25, 0.75, 1.25, 1.75, 6.0] {
        l.again(at(0, 12, 0), None);
        l.go(1.0);
        assert!(ticked(&mut l).is_empty());
        for k in 0..CHOICES as u32 {
            l.p.command(id::SIGN + k);
            l.go(gap);
        }
        l.go(8.0);
        assert_eq!(ticked(&mut l), [id::SIGN + CHOICES as u32 - 1], "every {gap} s");
    }
}

/// Nothing but the duck and what it holds: empty all around, and as big as it should be.
#[test]
fn its_picture_can_be_laid_on_anything() {
    let mut l = Life::new(at(0, 12, 0));
    let look = |l: &mut Life, what: &str| {
        l.p.redraw();
        let before = l.p.frame().body.px.clone();
        let c = l.p.portrait(1.0);
        assert!(l.p.frame().body.px[..] == before[..], "{what}: taking its picture has changed something");
        let alpha = |x: usize, y: usize| c.px[y * c.w + x][3];
        let on = c.px.iter().filter(|p| p[3] == 255).count();
        // (Its bed is higher than the duck; and for the new year there is paper in the air around it.)
        let (high, thin) = match what {
            "asleep" => (700, 3),
            "with paper" => (660, 4),
            _ => (620, 3),
        };
        assert!((380..high).contains(&c.h) && (300..900).contains(&c.w) && on * thin > c.w * c.h, "{what}: {} x {}, {on} solid", c.w, c.h);
        let rim = (0..c.w).flat_map(|x| [alpha(x, 0), alpha(x, 11), alpha(x, c.h - 1), alpha(x, c.h - 12)]);
        assert!(rim.chain((0..c.h).flat_map(|y| [alpha(0, y), alpha(11, y), alpha(c.w - 1, y), alpha(c.w - 12, y)])).all(|a| a == 0), "{what}: something touches the edge");
        // The words are as dark as nothing else but its eyes, and there are many of them.
        c.px.iter().filter(|p| p[3] == 255 && p[0] < 130 && p[1] < 80).count()
    };
    l.go(3.0);
    let bare = look(&mut l, "bare");
    for sign in 0..CHOICES as u32 {
        holds(&mut l, sign);
        let words = look(&mut l, if sign == YEAR { "with paper" } else { "with a sign" });
        assert!(words > bare + 1200, "sign {sign}: {words} dark spots, {bare} without");
    }
    l.p.command(id::BED);
    l.go(BED);
    look(&mut l, "asleep");
}

/// Whoever has its picture copied while it has something in its beak, hangs from a hand or plays sees within three seconds that
/// it has worked, and can read it.
#[test]
fn it_answers_in_the_middle_of_things() {
    let mut l = Life::new(at(0, 12, 0));
    // Till when nothing is to be seen of an answer, and for how long there is.
    let answer = |l: &mut Life, each: &mut dyn FnMut(&mut Life)| {
        l.p.command(id::COPY);
        l.step(0.02);
        assert!(l.asked.contains(&Ask::Copy));
        l.p.copied(Copied::Clipboard);
        let (mut first, mut long) = (99.0, 0.0);
        for i in 0..60 * 8 {
            each(l);
            l.step(1.0 / 60.0);
            let (said, note) = (l.p.words().unwrap_or_default(), l.p.written()[2]);
            if lines(Say::Copied).iter().any(|(t, _)| said == *t || !note.is_empty() && t.starts_with(note)) {
                first = f32::min(first, i as f32 / 60.0);
                long += 1.0 / 60.0;
            }
        }
        (first, long)
    };
    let mut all = Vec::new();
    for (what, game) in [("rope", id::ROPE), ("catch", id::CATCH)] {
        for after in [0.4, 1.5, 4.0, 9.0] {
            l.again(at(0, 12, 0), None);
            l.go(2.0);
            l.p.command(game);
            let mid = l.p.spot;
            for _ in 0..(after * 60.0) as u32 {
                l.step(1.0 / 60.0);
            }
            let mut t = 0.0f32;
            let mut play = |l: &mut Life| {
                t += 1.0 / 60.0;
                let u = l.p.unit();
                l.p.pointer(Pointer::Move(mid + Vec2::new((t * 2.0).sin(), -1.5) * u));
                if game == id::ROPE && (t / 0.55).floor() > ((t - 1.0 / 60.0) / 0.55).floor() {
                    l.p.pointer(Pointer::Down(mid - Vec2::Y * u));
                    l.p.pointer(Pointer::Up(mid - Vec2::Y * u));
                }
            };
            all.push((format!("{what} after {after} s"), answer(&mut l, &mut play)));
        }
    }
    for after in 0..12 {
        l.again(at(0, 12, 0), None);
        l.go(2.0);
        l.p.command(id::EAT);
        l.go(after as f64);
        let what = format!("{} after {after} s", l.p.doing());
        all.push((what, answer(&mut l, &mut |_| {})));
    }
    // Held in the air, and swung about.
    for after in [0.3, 2.0] {
        l.again(at(0, 12, 0), None);
        l.go(2.0);
        let belly = l.belly();
        l.p.pointer(Pointer::Down(belly));
        for i in 0..(after * 60.0) as i32 {
            l.p.pointer(Pointer::Move(belly - Vec2::Y * (i as f32 * 12.0).min(400.0)));
            l.step(1.0 / 60.0);
        }
        let mut t = 0.0f32;
        let what = format!("{} after {after} s", l.p.doing());
        let got = answer(&mut l, &mut |l| {
            t += 1.0 / 60.0;
            l.p.pointer(Pointer::Move(belly - Vec2::new((t * 5.0).sin() * 200.0, 400.0)));
        });
        all.push((what, got));
    }
    for (what, (first, long)) in all {
        assert!(first < 3.0 && long > 1.5, "{what}: an answer after {first} s, for {long} s");
    }
}

/// On its egg and under its cloud it stays: it does not get up to have its picture taken, but it does say how that went.
#[test]
fn it_answers_from_where_it_sits() {
    let mut l = Life::new(at(0, 12, 0));
    // (After days without them it does not stay for long, either.)
    for (what, first, doing, long) in [("quiet company", id::QUIET + 1, "brood", 40.0), ("days without them", id::DAYS, "gloom", 8.0)] {
        // It has just sat down, has been there for a while, or is saying something at the moment.
        for after in [Some(1.0), Some(long), None] {
            l.again(at(0, 12, 0), None);
            l.go(2.0);
            l.p.command(first);
            assert!((0..60 * 60).any(|i| {
                l.step(1.0 / 60.0);
                l.p.doing() == doing && after.map_or(l.p.words().is_some(), |t| i as f32 / 60.0 > t)
            }));
            let what = format!("{what}, after {after:?} s, saying {:?}", l.p.words());
            l.forget();
            l.p.command(id::COPY);
            l.step(1.0 / 60.0);
            assert!(l.asked.contains(&Ask::Copy));
            l.p.copied(Copied::Clipboard);
            let (mut first, mut long) = (99.0, 0.0);
            for i in 0..60 * 8 {
                l.step(1.0 / 60.0);
                if lines(Say::Copied).iter().any(|(t, _)| l.p.words() == Some(t)) {
                    first = f32::min(first, i as f32 / 60.0);
                    long += 1.0 / 60.0;
                }
            }
            assert!(first < 3.0 && long > 1.5, "{what}: an answer after {first} s, for {long} s");
            assert!(l.did.iter().all(|d| d.1 == doing), "{what}: it does {:?}", l.did);
        }
    }
}

/// Whatever is in its picture is there from edge to edge: a chick at the end of the stage, its bed, and the rope that goes through
/// under it, not through its feet.
#[test]
fn what_is_in_its_picture_is_whole() {
    let mut l = Life::new(at(0, 12, 0));
    // What is round ends softly. What has been cut off ends in a long line of pixels that are wholly covered.
    let look = |l: &mut Life, what: String| {
        let c = l.p.portrait(0.5);
        let full = |x: usize, y: usize| (c.px[y * c.w + x][3] == 255) as usize;
        // (Around that are twelve empty ones.)
        let (across, down) = (|y: usize| (0..c.w).map(|x| full(x, y)).sum::<usize>(), |x: usize| (0..c.h).map(|y| full(x, y)).sum::<usize>());
        for (side, n) in [("left", down(12)), ("right", down(c.w - 13)), ("upper", across(12)), ("lower", across(c.h - 13))] {
            assert!(n < 20, "{what}: something is cut off at the {side} edge, {n} pixels long");
        }
        c
    };
    // It runs from one end of the stage to the other, and pushes the chicks aside.
    l.p.command(id::CATCH);
    let mid = l.p.spot;
    for i in 0..60 * 18 {
        let far = if i / 90 % 2 == 0 { 3.6 } else { -3.6 };
        l.p.pointer(Pointer::Move(mid + Vec2::new(far, -1.5) * l.p.unit()));
        l.step(1.0 / 60.0);
        if i % 10 == 9 {
            look(&mut l, format!("catch, after {:.2} s", i as f32 / 60.0));
        }
    }
    l.again(at(0, 12, 0), None);
    l.go(1.0);
    l.p.command(id::ROPE);
    let (mid, mut rest) = (l.p.spot, 0);
    for i in 0..60 * 5 {
        if i == 140 {
            l.p.pointer(Pointer::Down(mid - Vec2::Y * l.p.unit()));
            l.p.pointer(Pointer::Up(mid - Vec2::Y * l.p.unit()));
        }
        l.step(1.0 / 60.0);
        if i % 10 == 9 {
            let high = look(&mut l, format!("rope, after {:.2} s", i as f32 / 60.0)).h;
            // Now the rope is under it, and it is in the air.
            assert!(i != 149 || high > rest + 35, "{high} pixels high in the air, {rest} on the ground");
            rest = high;
        }
    }
    // The bed is the one that people see: as wide, and with wood below the quilt.
    l.again(at(0, 12, 0), None);
    l.p.command(id::BED);
    l.go(BED);
    let c = look(&mut l, "asleep".into());
    let f = l.p.frame().body;
    let wide = |c: &Canvas| {
        let on = |x: &usize| (0..c.h).any(|y| c.px[y * c.w + x][3] > 200);
        (0..c.w).rfind(on).unwrap() - (0..c.w).find(on).unwrap()
    };
    let (seen, copied) = (wide(f) as f32 / 100.0, wide(&c) as f32 / 108.0);
    assert!((seen - copied).abs() < 0.08, "the bed is {seen} wide, and {copied} in the picture");
}

/// It says how the copying went; also when it is just doing something else, or nobody can see it.
#[test]
fn it_tells_how_the_picture_came_out() {
    let mut l = Life::new(at(0, 12, 0));
    for (to, say) in [(Copied::Clipboard, Say::Copied), (Copied::File, Say::Saved), (Copied::Nowhere, Say::NotCopied)] {
        for before in [None, Some(id::SIGN + THANKS), Some(id::EAT), Some(id::BED), Some(id::ROPE)] {
            l.again(at(0, 12, 0), None);
            l.go(2.0);
            if let Some(b) = before {
                l.p.command(b);
                l.go(9.0);
            }
            l.forget();
            l.p.command(id::COPY);
            l.step(0.25);
            assert!(l.asked.contains(&Ask::Copy));
            l.p.copied(to);
            let mut noted = false;
            for _ in 0..12 {
                l.step(0.25);
                let note = l.p.written()[2];
                noted |= !note.is_empty() && lines(say).iter().any(|(t, _)| t.starts_with(note));
            }
            // (In a game there is no time for bubbles.)
            assert!(if before == Some(id::ROPE) { noted } else { says(&l, say) }, "{to:?} after {before:?}: {:?}", l.said);
            if before == Some(id::SIGN + THANKS) {
                assert!(up(&mut l) && l.p.doing() == "sign", "it does {}", l.p.doing());
            }
        }
    }
}

/// When the menu is closed the game calls three, two, one, in large letters over the head of the duck; and just then the answer
/// comes, on the sign that a chick holds. Neither is written over the other, and there is time to read both. What it has said in a bubble while the menu was open
/// does not hang before the numbers either.
#[test]
fn an_answer_does_not_stand_in_the_way_of_three_two_one() {
    let mut l = Life::new(at(0, 12, 0));
    let phone = Area { x: 0.0, y: 0.0, w: 390.0, h: 760.0, scale: 1.0 };
    for (what, game, area, late) in [
        ("rope", id::ROPE, DESK, 0), ("rope, a little later", id::ROPE, DESK, 40), ("rope on a phone", id::ROPE, phone, 0),
        ("catch", id::CATCH, DESK, 0), ("catch on a phone", id::CATCH, phone, 0), ("catch on a phone, a little later", id::CATCH, phone, 40),
    ] {
        // The same once more without an answer: what is then to be seen where the numbers stand?
        let mut run = |answer: bool| {
            l.again(at(0, 12, 0), None);
            l.p.areas = vec![area];
            l.p.spot = Vec2::new(area.w * 0.5, area.h - 100.0);
            l.p.home = l.p.spot;
            l.go(2.0);
            l.p.command(game);
            // After the first jump, or when the first things fall, the menu is opened for a second.
            let menu = if game == id::ROPE { 190 } else { 360 };
            let (mut seen, mut read, mut both, mut says) = (Vec::new(), 0, 0, 0);
            for i in 0..menu + 60 * 5 {
                let (u, at) = (l.p.unit(), l.p.spot);
                l.p.pointer(Pointer::Move(at + Vec2::new((i as f32 / 30.0).sin() * 0.5, -1.5) * u));
                if game == id::ROPE && i == 150 {
                    l.p.pointer(Pointer::Down(at - Vec2::Y * u));
                    l.p.pointer(Pointer::Up(at - Vec2::Y * u));
                }
                if i == menu {
                    l.p.menu();
                }
                if i == menu + 60 {
                    l.p.menu_closed();
                }
                if i == menu + 60 + late && answer {
                    l.p.copied(Copied::Clipboard);
                }
                l.step(1.0 / 60.0);
                if i < menu + 60 {
                    continue;
                }
                let written = l.p.written().iter().any(|w| !w.is_empty() && lines(Say::Copied).iter().any(|(t, _)| t.starts_with(w)));
                read += written as usize;
                // (They go along with its head.)
                let over = Vec2::new(l.p.where_is(Vec3::Y * 1.9).x, at.y);
                let f = l.p.frame();
                let (lo, hi) = (over + Vec2::new(-0.36, -3.25) * u, over + Vec2::new(0.36, -2.35) * u);
                let there = |c: &gaga_core::canvas::Canvas| -> Vec<[u8; 4]> {
                    (lo.y as i32..hi.y as i32).flat_map(|y| (lo.x as i32..hi.x as i32).map(move |x| (x - f.x, y - f.y))).map(|(x, y)| {
                        if x < 0 || y < 0 || x as usize >= c.w { [0; 4] } else { c.px.get(y as usize * c.w + x as usize).copied().unwrap_or_default() }
                    }).collect()
                };
                let (air, body) = (there(f.air), there(f.body));
                // Letters as red as nothing else up there; and how much of the place is taken up, whatever by.
                let red = air.iter().filter(|p| p[3] == 255 && (150..200).contains(&p[0]) && p[1] < 90 && p[2] < 60).count() as f32;
                let taken = air.iter().zip(&body).filter(|(a, b)| a[3].max(b[3]) > 60).count() as f32;
                let number = red > 0.02 * u * u;
                both += (written && number) as usize;
                says += (number && l.p.words().is_some()) as usize;
                seen.push((number, red, taken));
            }
            (seen, read, both, says)
        };
        let ((plain, none, ..), (told, read, both, says)) = (run(false), run(true));
        assert!(none == 0 && read > 60 * 3 / 2 && both > 60, "{what}: the answer is there for {read} pictures, a number with it in {both}");
        // (The numbers sit on its head, and that is never quite still: neither a hair to one side counts, nor a single picture in
        // which one of them is just popping up.)
        let other = |a: f32, b: f32| (a - b).abs() > 0.15 * a;
        let hit = plain.iter().zip(&told).filter(|(a, b)| a.0 && (other(a.1, b.1) || other(a.2, b.2))).count();
        assert!(hit < 3, "{what}: the answer reaches the numbers in {hit} pictures");
        assert!(says == 0, "{what}: a bubble stands there with a number for {says} pictures");
    }
}

/// A finger on the bubble over its head.
fn answers(l: &mut Life) {
    l.p.frame();
    let (spot, unit) = (l.p.spot, l.p.unit());
    // (From above its curl on: what is lower belongs to the duck and to what it holds.)
    let on = (0..800).map(|i| spot + Vec2::new((i % 40) as f32 * 8.0 - 156.0, -2.4 * unit - (i / 40) as f32 * 5.0)).find(|q| l.p.solid(*q));
    let on = on.unwrap_or_else(|| panic!("no bubble to press: {:?} {:?}", l.did, l.said));
    assert!(l.p.pointer(Pointer::Down(on)));
    l.p.pointer(Pointer::Up(on));
}

/// One of them wishes a happy new year. It is there as long as people say that, first of those that are for fun: from Christmas on to
/// the fifth of January, and from a week before the lunar new year until the lanterns are lit. Held up, it stays until it is put away.
#[test]
fn the_one_for_the_new_year_is_there_in_its_season() {
    let mut l = Life::new(at(0, 12, 0));
    let signs = |l: &mut Life| -> Vec<u32> { choices(&l.p.menu()).iter().filter(|c| (id::SIGN..id::SIGN + CHOICES as u32).contains(&c.0)).map(|c| c.0 - id::SIGN).collect() };
    // So many days from 18 January 2027. (The lunar new year is on the sixth of February; in 2026 it was on the seventeenth.)
    for (day, date, is) in [
        (-25, (12, 24), false), (-24, (12, 25), true), (-18, (12, 31), true), (-17, (1, 1), true), (-13, (1, 5), true), (-12, (1, 6), false),
        (11, (1, 29), false), (12, (1, 30), true), (19, (2, 6), true), (33, (2, 20), true), (34, (2, 21), false), (164, (7, 1), false),
        (-343, (2, 9), false), (-342, (2, 10), true), (-321, (3, 3), true), (-320, (3, 4), false),
    ] {
        l.again(at(day, 12, 0), None);
        assert_eq!((l.now.month, l.now.day), date);
        let all = signs(&mut l);
        assert_eq!((all.len(), all[LEAVING] == YEAR), (CHOICES - !is as usize, is), "{date:?}: {all:?}");
    }
    // (Bedtime is at one.)
    l.again(at(-13, 23, 58), None);
    l.p.settings.bed = 60;
    l.go(2.0);
    l.p.command(id::SIGN + YEAR);
    l.go(180.0);
    assert!(l.now.day == 6 && which(&mut l) == Some(YEAR) && signs(&mut l)[LEAVING] == YEAR, "it does {}", l.p.doing());
    l.p.command(id::SIGN_DOWN);
    l.go(6.0);
    assert!(!up(&mut l) && !signs(&mut l).contains(&YEAR));
}

/// It comes down with a bang, and paper flies out from behind it, to the left and to the right. In its picture that hangs in the air.
/// With no other sign is there any.
#[test]
fn paper_flies_for_the_new_year() {
    let mut l = Life::new(at(0, 12, 0));
    // As loud as no part of the duck is, nor its signs; and beside both of them. (A foot may be lifted that far to the side.)
    let loud = |c: &Canvas, mid: f32, feet: f32, unit: f32| {
        let mut n = [0; 2];
        for (i, p) in c.px.iter().enumerate().take((feet - 0.6 * unit) as usize * c.w) {
            let x = (i % c.w) as f32 + 0.5 - mid;
            let (least, most) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            if x.abs() > 1.02 * unit && p[3] > 200 && most - least > 120 {
                n[(x > 0.0) as usize] += 1;
            }
        }
        n
    };
    for sign in [LUNCH, THANKS, 11, YEAR] {
        // (On the last day of the year its calendar would stand there, too; there is a button under its words; and now and then it takes
        // out something else first: not this time.)
        l.again(at(-20, 12, 0), None);
        l.p.settings.talk = false;
        l.go(2.0);
        l.p.play(by_name("sign", &format!("{sign}:0")).unwrap(), 0.2);
        let mut most = [0; 2];
        for _ in 0..180 {
            l.step(0.05);
            let (unit, spot) = (l.p.unit(), l.p.spot);
            let f = l.p.frame();
            for c in [&f.body, &f.air] {
                let n = loud(c, spot.x - f.x as f32, spot.y - f.y as f32, unit);
                most = [most[0].max(n[0]), most[1].max(n[1])];
            }
        }
        assert!(which(&mut l) == Some(sign));
        let c = l.p.portrait(1.0);
        let still = loud(&c, c.w as f32 / 2.0, c.h as f32 - 12.0, 216.0);
        if sign == YEAR {
            assert!(most.iter().all(|n| *n > 30) && still.iter().all(|n| *n > 900), "{most:?} flying, {still:?} in the picture");
        } else {
            assert_eq!((most, still), ([0; 2], [0; 2]), "sign {sign}");
        }
    }
}

/// It has given all its hints, and asked what it asks once in its life.
const ALL: u8 = 15;
/// The program starts on this day at this hour, long after it hatched, and people sit there.
fn begin(l: &mut Life, day: i64, hour: i64, knows: u8) {
    l.again(at(day, hour, 0), None);
    (l.p.memory.born, l.p.memory.knows, l.p.world) = (at(-60, 12, 0).unix, knows, there(3.0));
}
/// It tells them that it has a board for the new year: with these words.
fn offer(l: &Life) -> Option<&str> {
    let all: Vec<&str> = ALL_SAYS.iter().flat_map(|s| lines(*s)).filter(|(_, button)| *button == "举个牌").map(|(words, _)| *words).collect();
    l.said.iter().map(|(_, w)| w.as_str()).find(|w| all.contains(w))
}
/// Quarters of a second until it does, if that is within so many minutes. `types`: they press a key in this one.
fn offers_to(l: &mut Life, minutes: f64, types: impl Fn(usize) -> bool) -> Option<usize> {
    l.forget();
    (0..(minutes * 240.0) as usize).find(|i| {
        l.p.world = World { typing: types(*i), ..there(3.0) };
        l.step(0.25);
        offer(l).is_some()
    })
}
fn offers(l: &mut Life, minutes: f64) -> Option<usize> {
    offers_to(l, minutes, |_| false)
}

/// When people write to each other it tells them that it has one: on the last evening of the year, or on the first day of the next, and
/// again around the lunar new year; once each time. One press, and it takes it out; one more, and its picture can be sent.
#[test]
fn it_offers_the_one_for_the_new_year_by_itself() {
    let mut l = Life::new(at(0, 12, 0));
    begin(&mut l, -18, 14, ALL);
    assert_eq!(offers(&mut l, 120.0), None, "people are still at work");
    begin(&mut l, -18, 17, ALL);
    assert!(offers(&mut l, 20.0).is_some(), "{:?}", l.said);
    l.go(1.0);
    answers(&mut l);
    // (Short words do not stand there for long.)
    l.go(5.0);
    assert!(which(&mut l) == Some(YEAR) && says(&l, Say::SignYear), "it does {}, and says {:?}", l.p.doing(), l.said);
    l.asked.clear();
    answers(&mut l);
    l.go(1.0);
    assert!(l.asked.contains(&Ask::Copy), "{:?}", l.asked);
    // They know it now.
    l.p.command(id::SIGN_DOWN);
    l.go(6.0);
    for day in [-18, -17, -14] {
        l.now = at(day, 18, 0);
        assert_eq!(offers(&mut l, 30.0), None);
    }
    // The next one is in February: the evening before the new year is as good as the day itself.
    l.now = at(3, 18, 0);
    assert_eq!(offers(&mut l, 30.0), None);
    assert_eq!(l.p.memory.knows, ALL);
    l.now = at(18, 18, 0);
    assert!(offers(&mut l, 30.0).is_some(), "{:?}", l.said);
    // Who has found it in the menu need not be told; nor does it say anything to those who do not want to hear from it.
    begin(&mut l, -17, 10, ALL);
    l.p.command(id::SIGN + YEAR);
    l.go(9.0);
    l.p.command(id::SIGN_DOWN);
    l.go(6.0);
    assert_eq!((l.p.memory.knows, offers(&mut l, 30.0)), (ALL | Memory::WISHED, None));
    begin(&mut l, -17, 10, ALL);
    l.p.settings.talk = false;
    assert_eq!(offers(&mut l, 30.0), None);
}

/// Before the lunar new year, too, people are still at work on the last day: it waits for the evening. On the first three days of the year
/// it says so at any hour.
#[test]
fn it_offers_it_when_the_evening_begins() {
    let mut l = Life::new(at(0, 12, 0));
    // So many days from 18 January 2027: the last of December and the first of January, and those around the sixth of February.
    for (day, hour, is) in [(-18, 10, false), (-18, 18, true), (-17, 10, true), (-16, 18, false), (17, 18, false), (18, 10, false), (18, 15, false), (18, 17, true), (19, 10, true), (21, 10, true), (22, 10, false)] {
        begin(&mut l, day, hour, ALL);
        assert_eq!(offers(&mut l, 40.0).is_some(), is, "on {}-{} at {hour}: {:?}", l.now.month, l.now.day, l.said);
    }
}

/// They have been at work all day and have not touched it, so its spirits are low by the evening: it says so all the same, for that comes
/// only once a year. (The hints about itself wait for a better day.) When it is sad it has nothing to offer.
#[test]
fn it_offers_it_after_a_day_without_a_kind_word() {
    let mut l = Life::new(at(0, 12, 0));
    for (level, is) in [(70.0, true), (40.0, true), (25.0, true), (10.0, false)] {
        for day in [-18, 18] {
            begin(&mut l, day, 18, ALL & !Memory::MENU);
            l.p.mood.set(level);
            l.p.memory.knows |= if level > 50.0 { Memory::MENU } else { 0 };
            assert_eq!((offers(&mut l, 30.0).is_some(), l.p.memory.knows & Memory::MENU > 0), (is, level > 50.0), "day {day}, {level}: {:?}", l.said);
        }
    }
}

/// New year's day and the lunar new year are not the same, and people do not say the same: visits, bows and red envelopes are for the
/// second one.
#[test]
fn it_has_its_own_words_for_each_new_year() {
    let mut l = Life::new(at(0, 12, 0));
    let mut all = [const { Vec::<String>::new() }; 2];
    for (day, all) in [-18, 19].into_iter().zip(&mut all) {
        for _ in 0..6 {
            // (What it has said before it does not say again so soon.)
            begin(&mut l, day, 18, ALL);
            assert!(offers(&mut l, 20.0).is_some());
            all.push(offer(&l).unwrap().to_string());
            l.go(1.0);
            l.forget();
            answers(&mut l);
            l.go(9.0);
            assert!(which(&mut l) == Some(YEAR) && !l.said.is_empty(), "it does {}, and says {:?}", l.p.doing(), l.said);
            all.extend(l.said.iter().map(|s| s.1.clone()));
        }
    }
    let spring = |w: &String| ["拜", "红包", "过年", "春", "年年"].iter().any(|k| w.contains(k));
    assert!(!all[0].iter().any(spring), "in January: {:?}", all[0]);
    assert!(all[1].iter().any(spring) && !all[1].iter().any(|w| all[0].contains(w)), "{all:?}");
}

/// In the time machine it shows what it does at the end of the year, and that it has a board. That was no real evening: on the real one it
/// says so again. What people have found out about it meanwhile it does not forget.
#[test]
fn the_time_machine_does_not_use_up_the_real_evening() {
    let mut l = Life::new(at(0, 12, 0));
    begin(&mut l, -20, 15, Memory::PINCHED | Memory::LIFTED | Memory::ASKED);
    l.go(2.0);
    l.p.command(id::EVE);
    l.go(30.0);
    assert_eq!(which(&mut l), Some(YEAR));
    // (There it gives the hint about its menu, too. And now it need not say that it has a board.)
    assert_eq!(offers(&mut l, 15.0), None);
    assert_eq!(l.p.memory.knows, ALL | Memory::WISHED);
    // (Closed in the middle of it, it writes down what counts.)
    let kept = l.p.save();
    l.p.command(id::NOW);
    l.go(2.0);
    assert_eq!((l.now.month, l.now.day, l.p.memory.knows), (12, 29, ALL));
    l.now = at(-18, 18, 0);
    assert!(offers(&mut l, 20.0).is_some(), "on the real evening it says {:?}", l.said);
    l.again(at(-18, 18, 0), Some(&kept));
    assert!(offers(&mut l, 20.0).is_some(), "started again it says {:?}", l.said);
    // Who has been told before is not told again when he comes back.
    l.p.command(id::EVE);
    l.go(2.0);
    l.p.command(id::NOW);
    l.go(2.0);
    assert_eq!((l.p.memory.knows, offers(&mut l, 20.0)), (ALL | Memory::WISHED, None));
}

/// In the time machine they see all of that night: it tears the page off, and then it takes out its board by itself, also when a finger cuts
/// in. Back in the present that goes away again, and what they had it hold before comes back. What they have chosen themselves stays.
#[test]
fn in_the_time_machine_it_holds_it_up_by_itself() {
    let mut l = Life::new(at(0, 12, 0));
    // Nothing is done; it is poked while it tears; people take the board out themselves; it held up something else before.
    let cases = [
        ("left alone", false, false, None), ("poked", true, false, None), ("their own", false, true, None), ("after another one", false, false, Some(8)),
        ("poked, after another one", true, false, Some(8)), ("after the same one", false, false, Some(YEAR)), ("poked, after the same one", true, false, Some(YEAR)),
    ];
    for (what, poked, own, before) in cases {
        begin(&mut l, 0, 15, u8::MAX);
        l.go(2.0);
        if let Some(k) = before {
            l.p.command(id::SIGN + k);
            l.go(8.0);
            assert_eq!(which(&mut l), Some(k));
        }
        l.p.command(id::EVE);
        l.go(13.0);
        assert!(l.did("midnight") && which(&mut l).is_none(), "{what}: it does {}", l.p.doing());
        if poked {
            let q = l.belly();
            for e in [Pointer::Down(q), Pointer::Up(q)] { l.p.pointer(e); }
        }
        l.go(17.0);
        assert!(which(&mut l) == Some(YEAR) && says(&l, Say::SignYear), "{what}: it does {}, and says {:?}", l.p.doing(), l.said);
        if own {
            l.p.command(id::SIGN_DOWN);
            l.go(5.0);
            l.p.command(id::SIGN + YEAR);
            l.go(5.0);
        }
        l.p.command(id::NOW);
        // (The page says at once how it is now. Of a board that is just being put away it does not speak any more.)
        assert_eq!(l.p.how().contains('牌'), own || before.is_some(), "{what}, on the way back: {}", l.p.how());
        l.go(12.0);
        assert_eq!(which(&mut l), if own { Some(YEAR) } else { before }, "{what}, back in the present");
    }
}

/// Every new year is a new one, also if the computer was off all the time between the two, or asleep. Within the days of one of them it
/// says so once, however often the program starts.
#[test]
fn it_offers_it_again_at_the_next_turn_of_the_year() {
    let mut l = Life::new(at(0, 12, 0));
    // From the evening of the first of January to that of 5 February, or to the end of the next December.
    for (days, is) in [(1.0, false), (35.0, true), (364.0, true)] {
        for sleeps in [false, true] {
            begin(&mut l, -17, 18, ALL);
            assert!(offers(&mut l, 20.0).is_some());
            l.go(20.0);
            if sleeps {
                l.now = l.now.later(days * 86_400.0);
            } else {
                l.restart(days * 86_400.0);
            }
            // (It greets them first, and has a day to tell of.)
            l.p.world = there(3.0);
            l.go(60.0);
            assert_eq!(offers(&mut l, 60.0).is_some(), is, "{days} days later, {sleeps}: on {}-{} it says {:?}", l.now.month, l.now.day, l.said);
        }
    }
    // From the evening before to the day itself: that is the same one.
    begin(&mut l, -18, 18, ALL);
    assert!(offers(&mut l, 20.0).is_some());
    l.go(20.0);
    l.restart(16.0 * HOUR);
    assert_eq!((l.now.day, offers(&mut l, 60.0)), (1, None));
}

/// They are writing to somebody on such an evening: it lets a whole minute go by after the last key, and does not speak into the middle
/// of that. If there is no such minute all evening, late in the evening a short pause is enough.
#[test]
fn it_does_not_offer_it_to_somebody_who_is_writing() {
    let mut l = Life::new(at(0, 12, 0));
    // A few words every twenty seconds; then nothing more.
    for (hour, minutes) in [(17, 40.0), (18, 20.0)] {
        begin(&mut l, -18, hour, ALL);
        let last = (minutes * 240.0) as usize;
        let said = offers_to(&mut l, minutes + 20.0, |i| i < last && i % 80 < 20).expect("it never says so");
        assert!((last + 220..last + 1600).contains(&said), "{} seconds after the last key", (said as f64 - last as f64) * 0.25);
    }
    begin(&mut l, -18, 21, ALL);
    let said = offers_to(&mut l, 20.0, |i| i % 80 < 20);
    assert!(said.is_some_and(|i| i % 80 >= 20), "late in the evening: {said:?}");
}

/// The paper flies up beside its board, and never lies on its face.
#[test]
fn no_paper_lies_on_its_face() {
    let mut l = Life::new(at(0, 12, 0));
    for seed in 1..=4 {
        let mut seen = 0;
        l.again(at(-20, 12, 0), None);
        (l.p.rng, l.p.settings.talk) = (gaga_core::util::Rng::new(seed), false);
        l.go(2.0);
        // Once without that board, and once with it: both of them move alike, and only the paper is another.
        l.p.play(by_name("sign", &format!("{YEAR}:0")).unwrap(), 0.2);
        for i in 0..160 {
            l.step(0.025);
            let (unit, spot) = (l.p.unit(), l.p.spot);
            let face = [Vec3::new(0.0, 1.36, 0.80), Vec3::new(0.30, 1.36, 0.70), Vec3::new(-0.30, 1.36, 0.70), Vec3::new(0.0, 1.62, 0.62), Vec3::new(0.0, 1.10, 0.90)].map(|q| l.p.where_is(q));
            let f = l.p.frame();
            let mut hit = 0;
            for q in face {
                let mid = q - Vec2::new(f.x as f32, f.y as f32);
                let r = (0.10 * unit) as i32;
                for y in -r..=r {
                    for x in -r..=r {
                        let (x, y) = (mid.x as i32 + x, mid.y as i32 + y);
                        if (0..f.air.w as i32).contains(&x) && (0..f.air.h as i32).contains(&y) {
                            hit += (f.air.px[y as usize * f.air.w + x as usize][3] > 40) as usize;
                        }
                    }
                }
            }
            seen += f.air.px.iter().filter(|p| p[3] > 200).count();
            assert_eq!(hit, 0, "seed {seed}, {:.2} s: paper on its face at {spot}", i as f32 * 0.025);
        }
        assert!(seen > 1000, "there was no paper at all: {seen}");
    }
}

/// Some of the paper lies on both sides of it as long as that board is up, and asks for nothing: no wider picture, and no more of them. It
/// goes when the board does, or when somebody lifts the duck: not from one picture to the next, and it does not hang at its feet.
#[test]
fn some_paper_stays_as_long_as_the_board_is_up() {
    let mut l = Life::new(at(0, 12, 0));
    // So much colour there is on the ground beside this spot, as nothing else has that is there: on the left, and on the right.
    let lies = |l: &mut Life, spot: Vec2| {
        let unit = l.p.unit();
        let f = l.p.frame();
        let mut n = [0.0f32; 2];
        for (i, p) in f.air.px.iter().enumerate() {
            let (x, y) = ((i % f.air.w) as f32 + 0.5 + f.x as f32 - spot.x, (i / f.air.w) as f32 + 0.5 + f.y as f32 - spot.y);
            if x.abs() > 0.75 * unit && y.abs() < unit {
                let (least, most) = (p[0].min(p[1]).min(p[2]) as f32, p[0].max(p[1]).max(p[2]) as f32);
                n[(x > 0.0) as usize] += (most - least - 0.4 * p[3] as f32).max(0.0) / 255.0;
            }
        }
        n
    };
    let up = |l: &mut Life, sign: u32| {
        l.again(at(-16, 12, 0), None);
        l.p.settings.talk = false;
        l.go(2.0);
        l.p.play(by_name("sign", &format!("{sign}:0")).unwrap(), 0.2);
        l.p.world = there(8.0);
        for _ in 0..200 {
            l.step(0.05);
            l.p.frame();
        }
        let f = l.p.frame();
        ((f.body.w, f.body.h), l.p.pace())
    };
    let other = up(&mut l, 11);
    let spot = l.p.spot;
    assert!(lies(&mut l, spot).iter().all(|n| *n < 0.5));
    for what in ["down", "another", "lifted"] {
        assert_eq!(up(&mut l, YEAR), other, "the size of its picture, and how many of them there are");
        let n = lies(&mut l, spot);
        assert!(l.p.spot == spot && n.iter().all(|n| (30.0..300.0).contains(n)), "{n:?}");
        l.go(60.0);
        assert_eq!(lies(&mut l, spot), n, "it moves about");
        let on = l.belly();
        match what {
            "down" => l.p.command(id::SIGN_DOWN),
            "another" => l.p.command(id::SIGN + THANKS),
            _ => assert!(l.p.pointer(Pointer::Down(on))),
        }
        let all = n[0] + n[1];
        let mut was = all;
        for i in 0..90 {
            if what == "lifted" {
                // Four hundred pixels a second.
                l.p.pointer(Pointer::Move(on - Vec2::new(0.0, (i as f32 * 7.0).min(300.0))));
            }
            l.step(1.0 / 60.0);
            let now = lies(&mut l, spot).iter().sum::<f32>();
            assert!(was - now < 0.15 * all, "{what}: {was} and then {now} after {i} pictures, of {all}");
            was = now;
        }
        assert!(was < 0.5, "{what}: it still lies there: {was}");
    }
}

/// On the last evening of the year its calendar stands in the paper. The shade under that is under the paper, too: every snip looks as it does
/// on an evening without a calendar.
#[test]
fn no_shade_lies_across_the_paper() {
    let paper = |day: i64, seed: u64| {
        let mut l = Life::new(at(0, 12, 0));
        begin(&mut l, day, 20, ALL);
        (l.p.rng, l.p.settings.talk) = (gaga_core::util::Rng::new(seed), false);
        l.go(3.0);
        l.p.play(by_name("sign", &format!("{YEAR}:0")).unwrap(), 0.2);
        for _ in 0..200 {
            l.step(0.05);
            l.p.frame();
        }
        let (x, y) = (l.p.spot.x as i32, l.p.spot.y as i32);
        let f = l.p.frame();
        let w = f.air.w;
        let solid = f.air.px.iter().enumerate().filter(|(_, p)| p[3] == 255);
        solid.map(|(i, p)| ((i % w) as i32 + f.x - x, (i / w) as i32 + f.y - y, *p)).collect::<Vec<_>>()
    };
    for seed in 1..=6 {
        let (alone, beside) = (paper(-19, seed), paper(-18, seed));
        assert!(alone.len() > 150, "there is hardly any paper: {}", alone.len());
        let other = alone.iter().filter(|p| !beside.contains(p)).count();
        assert_eq!(other, 0, "seed {seed}: so many pixels of the paper, of {}, look different beside the calendar", alone.len());
    }
}

/// Nobody has changed its hours, so half past ten is its bedtime. But on the last evening of a year it does not go when it holds up the
/// board for the new one: it says so, once, stays up until that is here, and is in bed soon after. If they are there, it tears the page off
/// at midnight and has the board up again. On any other evening, and with any other board, it goes at its hour; and when they send it, at once.
#[test]
fn it_sees_the_old_year_out() {
    let mut l = Life::new(at(0, 12, 0));
    // From nine to one: what it holds up every ten minutes, and whether it sleeps; when it says that it stays up; and does the page come off?
    // `gone`: from this minute of the day on nobody is there. `sent`: they send it to bed at eleven.
    let mut evening = |day: i64, sign: u32, gone: u32, sent: bool| {
        begin(&mut l, day, 21, ALL);
        l.go(3.0);
        l.p.command(id::SIGN + sign);
        l.go(10.0);
        l.forget();
        let (mut log, mut quiet, today) = (vec![], 0.0, l.now.date());
        while l.now.date() == today || l.now.hour < 1 {
            let minute = l.now.minutes() + (l.now.date() - today) * 1440;
            // The mouse stirs now and then, as long as they are there.
            quiet = if quiet > 25.0 && minute < gone { 0.0 } else { quiet + 0.5 };
            l.p.world = there(quiet);
            l.step(0.5);
            if sent && minute == 1379 && l.now.minute == 0 {
                l.p.command(id::BED);
            }
            if l.now.minute % 10 == 0 && l.now.minutes() != minute % 1440 {
                log.push((l.now.hour as u32 * 100 + l.now.minute as u32, which(&mut l), l.p.asleep()));
            }
        }
        let told: Vec<_> = l.said.iter().filter(|s| lines(Say::Watch).iter().any(|w| w.0 == s.1)).map(|s| clock(s.0)).map(|n| (n.hour, n.minute)).collect();
        (log, told, l.did("midnight"))
    };
    let (always, never) = (9999, 0);
    // The last of December, and the eve of the lunar new year (which has no page to be torn off).
    for (day, page) in [(-18, true), (18, false)] {
        let (log, told, midnight) = evening(day, YEAR, always, false);
        assert!(log.len() == 24 && log.iter().all(|l| if (30..=100).contains(&l.0) { l.1.is_none() } else { l.1 == Some(YEAR) && !l.2 }), "day {day}: {log:?}");
        assert!(told == [(22, 30)] && midnight == page, "day {day}: it says so at {told:?}, and the page comes off: {midnight}");
        // Nobody is there, all evening: it stands in for them until midnight, says nothing, and goes to bed when that is over.
        let (log, told, midnight) = evening(day, YEAR, never, false);
        assert!(log.iter().all(|l| if (30..=100).contains(&l.0) { l.2 } else { l.1 == Some(YEAR) }) && told.is_empty() && !midnight, "day {day}: {log:?} {told:?}");
    }
    // They send it to bed.
    let (log, told, _) = evening(-18, YEAR, always, true);
    assert!(log.iter().filter(|l| l.0 > 2300).all(|l| l.2 && l.1.is_none()) && told.len() == 1, "{log:?} {told:?}");
    // The evening before; and another board.
    for (day, sign) in [(-19, YEAR), (-18, LUNCH)] {
        let (log, told, _) = evening(day, sign, always, false);
        assert!(log.iter().filter(|l| l.0 > 2230).all(|l| l.1.is_none()) && told.is_empty(), "day {day}, board {sign}: {log:?} {told:?}");
    }
}

/// So many seconds with people there: the mouse stirs now and then, and nobody types.
fn beside(l: &mut Life, secs: f64) {
    for i in 0..(secs * 4.0) as usize {
        l.p.world = there((i % 100) as f32 * 0.25);
        l.step(0.25);
    }
}
/// It stands there with its board for the new year. (Whoever has looked that up in its menu closes it again.)
fn wishes(l: &mut Life) -> bool {
    let is = l.p.doing() == "sign" && which(l) == Some(YEAR);
    l.p.menu_closed();
    is
}

/// Once they have had it put up its board for the new year, that stays up all through the last day of the old one: whatever its wings are
/// needed for meanwhile, when that is over it takes it up again, without a word. Whoever comes home, or has watched a film, is greeted
/// from behind it. They have told it otherwise when they have it put that away, choose another one that is not about their being out, or
/// send it to bed. And on any other day a board that had to go does not come back.
#[test]
fn it_takes_its_board_up_again_on_the_last_day() {
    let mut l = Life::new(at(0, 12, 0));
    let out = |l: &mut Life, minutes: f64| {
        alone(l, minutes);
        l.p.world = there(0.5);
        l.step(0.5);
    };
    let film = |l: &mut Life| {
        for _ in 0..1200 {
            l.p.world = World { hush: true, ..there(3.0) };
            l.step(1.0);
        }
    };
    let ask = |l: &mut Life, id: u32| {
        l.p.command(id);
        l.go(2.0);
        assert!(!["idle", "bye"].contains(&l.p.doing()), "{id}: it does {}", l.p.doing());
        (0..1200).find(|_| {
            beside(l, 0.5);
            matches!(l.p.doing(), "idle" | "sign")
        });
    };
    for day in [-18, 18] {
        for (hour, is) in [(9, true), (18, true)] {
            begin(&mut l, day, hour, ALL);
            l.go(3.0);
            l.p.command(id::SIGN + YEAR);
            l.go(12.0);
            assert!(wishes(&mut l) == is);
            // Home from a meal: it has not moved, and says a word to them; home from a coffee soon after: not a word.
            for (minutes, words) in [(90.0, 1), (15.0, 0)] {
                l.forget();
                out(&mut l, minutes);
                assert!(wishes(&mut l), "day {day}, {hour}:00, {minutes} minutes: it does {}", l.p.doing());
                l.go(10.0);
                assert!(wishes(&mut l) && !l.did("hello") && l.said.len() == words && (words == 0 || says(&l, Say::Returned)), "day {day}, {hour}:00, {minutes} minutes: {:?} {:?}", l.did, l.said);
            }
            alone(&mut l, 40.0);
            beside(&mut l, 30.0);
            l.forget();
            film(&mut l);
            beside(&mut l, 20.0);
            assert!(wishes(&mut l) && !l.did("hello"), "day {day}, {hour}:00, after a film: {:?}", l.did);
            // They play with it; they feed it; they are out once more, and have it say so.
            for id in [id::EAT, id::EAT + 4, id::DO + 1, id::ROPE, id::DO + 3] {
                l.forget();
                ask(&mut l, id);
                beside(&mut l, 60.0);
                assert!(wishes(&mut l) && !says(&l, Say::SignYear) && !says(&l, Say::SignSpring), "day {day}, {hour}:00, {id}: it does {}, and did {:?} {:?}", l.p.doing(), l.did, l.said);
            }
            l.p.command(id::SIGN + LUNCH);
            l.go(8.0);
            assert_eq!(which(&mut l), Some(LUNCH));
            out(&mut l, 30.0);
            beside(&mut l, 60.0);
            assert!(wishes(&mut l) && says(&l, Say::Held), "day {day}, {hour}:00: {:?}", l.said);
            // It hides, and comes out again.
            l.p.command(id::HIDE);
            l.go(3.0);
            l.p.hidden = true;
            l.go(600.0);
            l.p.command(id::SHOW);
            l.p.hidden = false;
            beside(&mut l, 60.0);
            assert!(wishes(&mut l), "day {day}, {hour}:00, out of hiding: it does {}", l.p.doing());
            // Now it is enough: the board stays away, whatever comes.
            l.p.command(id::SIGN_DOWN);
            beside(&mut l, 600.0);
            assert!(!wishes(&mut l));
            ask(&mut l, id::EAT + 1);
            beside(&mut l, 120.0);
            assert!(!wishes(&mut l), "day {day}, {hour}:00: it comes back when they have had enough of it");
        }
        // Another one that is not about their being out; and to bed with it.
        for (id, gone) in [(id::SIGN + THANKS, id::EAT), (id::BED, id::UP)] {
            begin(&mut l, day, 19, ALL);
            l.go(3.0);
            l.p.command(id::SIGN + YEAR);
            l.go(12.0);
            l.p.command(id);
            l.go(15.0);
            l.p.command(gone);
            beside(&mut l, 240.0);
            assert!(l.p.doing() != "sign", "day {day}, {id}: it does {}", l.p.doing());
        }
    }
    // The day before; and the first day of the year.
    for day in [-19, -17, 17, 19] {
        begin(&mut l, day, 18, ALL);
        l.go(30.0);
        l.p.command(id::SIGN + YEAR);
        l.go(12.0);
        assert!(wishes(&mut l), "day {day}: it does {}", l.p.doing());
        ask(&mut l, id::EAT);
        beside(&mut l, 240.0);
        assert!(!wishes(&mut l), "day {day}: it comes back by itself");
    }
}

/// What it says within so long, and for how many seconds each of it stands there.
fn stands(l: &mut Life, secs: f64) -> Vec<(String, f64)> {
    let (mut log, mut was): (Vec<(String, f64)>, Option<String>) = (vec![], l.p.words().map(str::to_string));
    for _ in 0..(secs * 30.0) as usize {
        l.step(1.0 / 30.0);
        let now = l.p.words().map(str::to_string);
        match &now {
            Some(w) if now != was => log.push((w.clone(), 0.0)),
            Some(_) => log.last_mut().map_or((), |q| q.1 += 1.0 / 30.0),
            None => {}
        }
        was = now;
    }
    log
}

/// On that evening they have it change its board for one that says where they are, and come back late: first it tells them how long it has stood
/// in for them, or asks whether that may go; and when people have read that, and not before, that it stays up tonight. All of it is said.
#[test]
fn back_from_dinner_on_the_last_evening_they_hear_everything_to_the_end() {
    let mut l = Life::new(at(0, 12, 0));
    let of = |s: Say, w: &str| lines(s).iter().any(|(t, _)| if t.contains('%') { t.split('%').all(|p| w.contains(p)) } else { w == *t });
    let mut bad = vec![];
    for day in [-18, 18] {
        for (sign, minutes) in [(LUNCH, 50.0), (HOME, 12.0), (LUNCH, 7.0)] {
            // When they have moved the mouse they may type at once, or sit there and look at it.
            for types in [false, true] {
                begin(&mut l, day, 21, ALL);
                // (They leave before its hour has come, else they would have heard that it stays up when they did.)
                l.now = clock(at(day, 22, 35).unix - minutes * 60.0 - 40.0);
                l.go(3.0);
                l.p.command(id::SIGN + YEAR);
                l.go(20.0);
                l.p.command(id::SIGN + sign);
                l.go(17.0);
                assert_eq!(which(&mut l), Some(sign));
                l.p.menu_closed();
                alone(&mut l, minutes);
                l.forget();
                l.p.world = World { typing: types, ..there(0.5) };
                l.go(if types { 20.0 } else { 0.0 });
                l.p.world = there(0.5);
                let first = if minutes < 10.0 { Say::SignBack } else { Say::Held };
                let log = stands(&mut l, 100.0);
                let (a, b) = (log.iter().position(|q| of(first, &q.0)), log.iter().position(|q| of(Say::Watch, &q.0)));
                let all = log.iter().all(|(w, stood)| stood - 0.22 - written(w) > 0.95);
                if !(all && a.is_some() && b > a) {
                    bad.push(format!("day {day}, {} minutes, typing: {types}: {log:?}", minutes));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A sign says that they are not there, and a film of some minutes is over. If nobody has touched the computer it ended by itself: the sign stays
/// where it is. If they have ended it, the sign asks them whether it may go, and nothing else does: neither do its words go before people have
/// read them, nor its button before they can press that.
#[test]
fn a_sign_outlasts_a_film_and_asks_by_itself() {
    let mut bad = vec![];
    for sign in [LUNCH, HOME] {
        for minutes in [2.0, 4.0, 5.2, 7.5, 9.8, 45.0] {
            for ended in [false, true] {
                let what = format!("sign {sign}, {minutes} minutes, they have ended it: {ended}");
                let mut l = Life::new(at(0, 12, 0));
                holds(&mut l, sign);
                let mut quiet = 0.0;
                for _ in 0..(minutes * 240.0) as usize {
                    quiet += 0.25;
                    l.p.world = World { hush: true, ..there(quiet) };
                    l.step(0.25);
                }
                l.forget();
                l.p.world = there(if ended { 0.5 } else { quiet });
                let log = stands(&mut l, 8.0);
                if l.did("hello") || log.iter().any(|(w, stood)| stood - 0.22 - written(w) < 0.95) {
                    bad.push(format!("{what}: {log:?} {:?}", l.did));
                }
                // (Short enough: they were there all the time. Long enough: it puts it away by itself and tells them.)
                let asks = ended && (3.0..10.0).contains(&minutes);
                if says(&l, Say::SignBack) != asks || up(&mut l) == (ended && minutes > 10.0) {
                    bad.push(format!("{what}: it asks {}, it is up {}", says(&l, Say::SignBack), up(&mut l)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// On that evening they may send it to bed at any moment: when it has just got the board and is still taking it out, when it wipes that after
/// a pinch, when it takes it up again after a meal, when it has put it down to tear the page off. It goes, and whatever wakes it, the board
/// stays away. That stays away, too, when they have had enough of it while the page comes off.
#[test]
fn sent_to_bed_it_goes_whatever_its_wings_are_at() {
    let mut l = Life::new(at(0, 12, 0));
    let mut bad = vec![];
    for day in [-18, 18] {
        for how in ["just chosen", "pinched", "after a meal", "at midnight"] {
            for late in [0.25, 1.0, 1.75, 2.5, 3.5, 4.5, 5.5, 8.0, 11.0] {
                begin(&mut l, day, 23, ALL);
                l.go(3.0);
                l.p.command(id::SIGN + YEAR);
                match how {
                    "just chosen" => {}
                    "pinched" => {
                        beside(&mut l, 15.0);
                        let q = l.belly();
                        for e in [Pointer::Down(q), Pointer::Up(q)] { l.p.pointer(e); }
                    }
                    "after a meal" => {
                        beside(&mut l, 15.0);
                        l.p.command(id::EAT);
                        beside(&mut l, 2.0);
                        (0..400).find(|_| { beside(&mut l, 0.25); l.p.doing() == "sign" });
                    }
                    _ => {
                        l.now = at(day, 23, 59);
                        beside(&mut l, 60.0);
                    }
                }
                beside(&mut l, late);
                let mut downed = false;
                if how == "at midnight" && l.p.doing() == "midnight" {
                    // (Its menu was open already when that began.)
                    let kept = (l.now, l.p.save());
                    l.p.command(id::SIGN_DOWN);
                    beside(&mut l, 60.0);
                    if wishes(&mut l) { bad.push(format!("day {day}, {how}, {late} s later: they have had enough of it, and it is up again")); }
                    l.again(kept.0, Some(&kept.1));
                    downed = true;
                }
                if downed { continue; }
                l.p.command(id::BED);
                beside(&mut l, 45.0);
                if !l.p.asleep() {
                    bad.push(format!("day {day}, {how}, {late} s later: it does {}", l.p.doing()));
                    continue;
                }
                l.p.command(id::UP);
                beside(&mut l, 60.0);
                if wishes(&mut l) { bad.push(format!("day {day}, {how}, {late} s later: woken up it takes the board out again")); }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// They come home on that evening when its hour is over, or their film ends then: it tells them that it stays up, and has nothing else to say
/// for a while. And it does not say that from its egg: there it keeps its beak shut, until quiet company is over and the board is up again.
#[test]
fn that_it_stays_up_it_says_by_itself_and_in_its_own_time() {
    let mut l = Life::new(at(0, 12, 0));
    let watch = |w: &str| lines(Say::Watch).iter().any(|t| t.0 == w);
    for day in [-18, 18] {
        for (what, minutes, film) in [("home from a walk", 20.0, false), ("home from a meal", 90.0, false), ("a film", 25.0, true)] {
            begin(&mut l, day, 20, ALL);
            l.go(3.0);
            l.p.command(id::SIGN + YEAR);
            l.go(12.0);
            l.now = clock(at(day, 22, 45).unix - minutes * 60.0);
            if film {
                for _ in 0..(minutes * 60.0) as usize {
                    l.p.world = World { hush: true, ..there(3.0) };
                    l.step(1.0);
                }
            } else {
                alone(&mut l, minutes);
            }
            l.p.world = there(0.5);
            let log = stands(&mut l, 12.0);
            assert!(log.len() == 1 && watch(&log[0].0) && log[0].1 > 2.2, "day {day}, {what}: {log:?}");
            assert!(wishes(&mut l), "day {day}, {what}: it does {}", l.p.doing());
        }
        for (hour, minute) in [(22, 10), (22, 49)] {
            begin(&mut l, day, 20, ALL);
            l.go(3.0);
            l.now = at(day, hour, minute);
            l.p.command(id::SIGN + YEAR);
            l.go(10.0);
            l.p.command(id::QUIET);
            l.go(6.0);
            assert_eq!(l.p.doing(), "brood");
            l.forget();
            while l.p.brooding().is_some_and(|left| left > 5.0) {
                beside(&mut l, 5.0);
                assert!(l.said.is_empty() && l.p.doing() == "brood", "day {day}, {hour}:{minute}: it does {}, and says {:?}", l.p.doing(), l.said);
            }
            beside(&mut l, 15.0 * 60.0);
            assert!(wishes(&mut l) && l.said.iter().any(|s| watch(&s.1)), "day {day}, {hour}:{minute}: it does {}, and says {:?}", l.p.doing(), l.said);
        }
    }
}

/// They turn its clock while it has a board in its wings: that has to go for the night, or for the old calendar; back in the present another one
/// comes, or the one that it has shown them goes. What it says about the clock waits for that, and then stands there until it has been read.
#[test]
fn what_it_says_about_the_clock_waits_for_the_board() {
    let mut l = Life::new(at(0, 12, 0));
    let mut bad = vec![];
    type Turns<'a> = &'a [(u32, f64)];
    let cases: [(&str, Option<u32>, Turns); 8] = [
        ("back from the last evening", None, &[(id::EVE, 30.0), (id::NOW, 0.0)]), ("back from it with another board", Some(THANKS), &[(id::EVE, 30.0), (id::NOW, 0.0)]),
        ("the evening", Some(THANKS), &[(id::EVENING, 0.0)]), ("the last evening", Some(THANKS), &[(id::EVE, 0.0)]), ("the morning", Some(THANKS), &[(id::MORNING, 0.0)]),
        ("back from the evening", Some(THANKS), &[(id::EVENING, 40.0), (id::NOW, 0.0)]), ("some hours, and back", Some(THANKS), &[(id::HOURS, 6.0), (id::NOW, 0.0)]),
        ("back without a board", None, &[(id::HOURS, 6.0), (id::NOW, 0.0)]),
    ];
    for (what, before, ids) in cases {
        begin(&mut l, 0, 15, ALL | Memory::WISHED);
        l.go(2.0);
        if let Some(k) = before {
            l.p.command(id::SIGN + k);
            l.go(9.0);
        }
        for (id, wait) in ids {
            l.p.command(*id);
            l.go(*wait);
        }
        let log = stands(&mut l, 12.0);
        let about: Vec<_> = log.iter().filter(|(w, _)| lines(Say::ClockJump).iter().any(|t| t.0 == w)).collect();
        if about.len() != 1 || about[0].1 < 2.2 {
            bad.push(format!("{what}: {log:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The clock strikes twelve while it is at something with them, and its board had to go for that: when it is done it tears the page off, and
/// then the board is up again.
#[test]
fn at_midnight_it_may_have_its_wings_full() {
    let mut l = Life::new(at(0, 12, 0));
    for id in [id::EAT, id::DO + 1, id::QUIET] {
        begin(&mut l, -18, 23, ALL);
        l.go(3.0);
        l.p.command(id::SIGN + YEAR);
        l.go(12.0);
        l.now = at(-18, 23, 59);
        beside(&mut l, 50.0);
        l.p.command(id);
        beside(&mut l, 11.0);
        assert!(l.now.day == 1 && !matches!(l.p.doing(), "midnight" | "sign"), "{id}: it does {}", l.p.doing());
        if id == id::QUIET {
            l.p.command(id::ENOUGH);
        }
        beside(&mut l, 9.0 * 60.0);
        assert!(l.did("midnight") && wishes(&mut l), "{id}: it does {}, and did {:?}", l.p.doing(), l.did);
    }
}

/// It holds up the board for the new year when that begins: it puts it away to tear off the last page, says what it has to say, and takes
/// it out again. That is its own idea, so there is no sound; and no word if people do not want to hear any. A finger that cuts in does not
/// make it forget that.
#[test]
fn at_midnight_the_board_comes_out_again() {
    let mut l = Life::new(at(0, 12, 0));
    for (talk, pinched) in [(true, false), (false, false), (true, true)] {
        begin(&mut l, -18, 23, ALL);
        (l.p.settings.bed, l.p.settings.talk) = (60, talk);
        l.go(3.0);
        l.p.command(id::SIGN + YEAR);
        l.go(10.0);
        assert!(which(&mut l) == Some(YEAR));
        // Nobody touches it any more; the mouse stirs now and then.
        l.p.world = there(8.0);
        l.now = at(-18, 23, 57);
        l.go(175.0);
        l.forget();
        for _ in 0..80 {
            l.step(0.25);
            if pinched && l.p.doing() == "midnight" {
                l.go(3.0);
                let on = l.belly();
                l.p.pointer(Pointer::Down(on));
                l.go(0.5);
                l.p.pointer(Pointer::Up(on));
                break;
            }
        }
        l.go(25.0);
        assert!((l.now.month, l.now.day) == (1, 1) && l.did("midnight"), "{:?}", l.did);
        assert!(which(&mut l) == Some(YEAR), "talk {talk}, pinched {pinched}: it does {}, and did {:?}", l.p.doing(), l.did);
        assert_eq!(l.said.is_empty(), !talk, "{:?}", l.said);
        if !pinched {
            assert_eq!(l.cues, 0, "it makes a noise by itself");
        }
        if talk && !pinched {
            // Its words about midnight are read before the board comes up.
            let sign = l.did.iter().rposition(|d| d.1 == "sign").map(|i| l.did[i].0).unwrap();
            assert!(l.said.len() == 2 && sign - l.said[0].0 > 3.0, "{:?} {:?}", l.said, l.did);
        }
    }
}
