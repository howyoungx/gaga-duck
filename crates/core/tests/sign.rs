//! The wooden sign: it holds it up as long as people are away and tells them about it, whatever comes in between finds
//! its wings free, and its picture can be sent to anybody.
mod common;
use common::*;
use gaga_core::acts::sign::{CHOICES, LEAVING};
use gaga_core::canvas::Canvas;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::lines::{lines, Say};
use gaga_core::look;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Ask, Pointer};
use gaga_core::portrait::Copied;
use gaga_core::soft::Node;

const LUNCH: u32 = 0;
const THANKS: u32 = 7;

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
        // (Its bed is higher than the duck.)
        assert!((380..if what == "asleep" { 700 } else { 620 }).contains(&c.h) && (300..900).contains(&c.w) && on * 3 > c.w * c.h, "{what}: {} x {}, {on} solid", c.w, c.h);
        let rim = (0..c.w).flat_map(|x| [alpha(x, 0), alpha(x, 11), alpha(x, c.h - 1), alpha(x, c.h - 12)]);
        assert!(rim.chain((0..c.h).flat_map(|y| [alpha(0, y), alpha(11, y), alpha(c.w - 1, y), alpha(c.w - 12, y)])).all(|a| a == 0), "{what}: something touches the edge");
        // The words are as dark as nothing else but its eyes, and there are many of them.
        c.px.iter().filter(|p| p[3] == 255 && p[0] < 130 && p[1] < 80).count()
    };
    l.go(3.0);
    let bare = look(&mut l, "bare");
    for sign in 0..CHOICES as u32 {
        holds(&mut l, sign);
        let words = look(&mut l, "with a sign");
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
