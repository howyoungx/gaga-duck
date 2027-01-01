//! Every line of the menu in every state it can be in, also lines of a menu that was opened a moment earlier, when
//! things were still different: nothing breaks, nothing hangs, and whoever chooses something sees or hears an answer.
mod common;
use common::*;
use gaga_core::glam::Vec2;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Ask, Pointer, World};

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Awake,
    Night,
    Nap,
    /// Woken in the middle of the night.
    Late,
    Gloom,
    Sad,
    Away,
    /// It has just come home.
    Back,
    Hidden,
    HiddenNight,
    HiddenAway,
    Bye,
    Leaves,
    /// Somebody holds it by the belly; carries it.
    Held,
    Carried,
    Egg,
    /// The time machine: three days alone, in the evening.
    Days,
    Evening,
    Return,
    /// Something fills the screen.
    Film,
    FilmNight,
    Typing,
    Reacting,
    Meal,
    Game,
    /// On its egg.
    Quiet,
    /// It holds up a sign for people.
    Sign,
}
use State::*;
const STATES: [State; 27] = [
    Awake, Night, Nap, Late, Gloom, Sad, Away, Back, Hidden, HiddenNight, HiddenAway, Bye, Leaves, Held, Carried, Egg, Days, Evening, Return, Film,
    FilmNight, Typing, Reacting, Meal, Game, Quiet, Sign,
];

fn bring(l: &mut Life, s: State) {
    let night = matches!(s, Night | Late | HiddenNight | FilmNight);
    let now = if night { at(0, 23, 40) } else { at(0, 15, 0) };
    l.again(now, None);
    l.go(1.5);
    let hide = |l: &mut Life| {
        l.p.command(id::HIDE);
        l.go(2.0);
        assert!(l.asked.contains(&Ask::Hide), "{s:?}");
        l.p.hidden = true;
    };
    match s {
        Awake | Night => {}
        Nap => l.p.command(id::BED),
        Late => l.p.command(id::UP),
        Gloom => l.p.mood.set(0.0),
        Sad => l.p.mood.set(12.0),
        Away => l.leaves(),
        Back => {
            l.leaves();
            l.quick(1800.0, 1.0);
        }
        Hidden | HiddenNight => hide(l),
        HiddenAway => {
            l.leaves();
            hide(l);
        }
        Bye => l.p.command(id::HIDE),
        Leaves => {
            l.p.mood.set(0.0);
            for _ in 0..4000 {
                if l.p.doing() == "leave" {
                    break;
                }
                l.step(1.0);
            }
        }
        Held | Carried => {
            let q = l.belly();
            assert!(l.p.pointer(Pointer::Down(q)));
            l.go(0.5);
            if s == Carried {
                l.p.pointer(Pointer::Move(q - Vec2::new(200.0, 300.0)));
                l.go(0.5);
                assert_eq!(l.p.doing(), "carry");
            }
        }
        Egg => {
            l.p.memory.born = 0.0;
            l.p.begin();
        }
        Days => l.p.command(id::DAYS),
        Evening => l.p.command(id::EVENING),
        Return => {
            l.leaves();
            l.p.command(id::RETURN);
        }
        Film | FilmNight => l.p.world = World { hush: true, ..there(1.0) },
        Typing => l.p.world = World { typing: true, ..there(1.0) },
        Reacting => {
            let q = l.belly();
            l.p.pointer(Pointer::Down(q));
            l.p.pointer(Pointer::Up(q));
        }
        Meal => l.p.command(id::EAT),
        Game => l.p.command(id::ROPE),
        Quiet => l.p.command(id::QUIET),
        Sign => l.p.command(id::SIGN),
    }
    match s {
        // These are over in a moment: the choice comes right into them.
        Bye | Reacting | Meal | Game | Egg | Leaves => {}
        _ => l.go(4.0),
    }
}

const ALL: [u32; 79] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 20, 21, 22, 24, 25, 26, 28, 29, 30, 32, 33, 34, 35, 36, 40, 41, 42, 43, 44, 45, 50, 51, 52, 53,
    60, 61, 62, 63, 64, 65, 66, 67, 68, 80, 81, 82, 83, 84, 85, 86, 100, 101, 102, 103, 104, 105, 106, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128,
    129, 130, 131, 132, 133,
];
/// Numbers nobody has given out.
const NOTHING: [u32; 18] = [0, 17, 19, 23, 27, 31, 37, 46, 49, 54, 69, 79, 87, 99, 107, 117, 134, u32::MAX];

/// Chooses each line in each of these states.
fn choose(states: &[State]) {
    let mut l = Life::new(at(0, 15, 0));
    let mut silent = vec![];
    for &s in states {
        for id in ALL.into_iter().chain(NOTHING) {
            bring(&mut l, s);
            let what = format!("{s:?}, {id}");
            l.p.menu();
            let was = (l.p.how(), l.p.doing(), l.p.asleep(), l.p.busy());
            // Nothing to answer: a number nobody has given out; it is in bed already, or it is now; nobody can see it;
            // it is in the middle of something else people have asked for.
            let free = NOTHING.contains(&id)
                || id == id::BED && was.2
                || id == id::NOW && l.p.skew == 0.0
                || id > 99 && l.p.world.hush
                || was.3 && !matches!(s, Held | Carried);
            l.forget();
            l.p.command(id);
            if matches!(s, Held | Carried) {
                l.go(0.5);
                l.p.pointer(Pointer::Up(l.p.spot));
            }
            l.go(4.0);
            let first = l.did.first().map(|d| d.1);
            let seen = l.did.len() > 1 || first != Some(was.1) || !l.said.is_empty() || !l.asked.is_empty() || l.cues > 0 || l.p.how() != was.0;
            if !seen && !free {
                silent.push(what.clone());
            }
            // The program around it does what it was asked for.
            for a in std::mem::take(&mut l.asked) {
                match a {
                    Ask::Hide => l.p.hidden = true,
                    Ask::Show => l.p.hidden = false,
                    _ => {}
                }
            }
            l.go(26.0);
            // It is not stuck: unless it is away (or on its way) or hidden or in a game, a pinch gets through to it. (With
            // its snow ducks it hops from one to the next.)
            l.p.world = there(1.0);
            assert!(l.level().is_finite() && (0.0..=100.0).contains(&l.level()), "{what}: {}", l.level());
            if l.p.gone().is_none() && !l.p.hidden && !matches!(l.p.doing(), "rope" | "catch" | "feed" | "leave" | "back" | "snow") && !gaga_core::acts::together::DEEDS.iter().any(|d| d.name == l.p.doing()) {
                let touched = l.p.memory.touched;
                let q = l.belly();
                let q = common::takes_hold(&mut l, q);
                l.go(0.25);
                l.p.pointer(Pointer::Up(q));
                l.go(0.5);
                assert_eq!(l.p.memory.touched, touched + 1, "{what}: it does not feel a pinch, it does {}", l.p.doing());
            }
        }
    }
    assert!(silent.is_empty(), "no answer: {silent:#?}");
}

#[test]
fn every_choice_is_answered_by_day() {
    choose(&[Awake, Nap, Gloom, Sad, Typing, Film]);
}
#[test]
fn every_choice_is_answered_at_night() {
    choose(&[Night, Late, FilmNight]);
}
#[test]
fn every_choice_is_answered_while_it_is_away() {
    choose(&[Away, Back, Leaves, Return]);
}
#[test]
fn every_choice_is_answered_while_it_is_hidden() {
    choose(&[Hidden, HiddenNight, HiddenAway, Bye]);
}
#[test]
fn every_choice_is_answered_in_a_hand_and_in_the_egg() {
    choose(&[Held, Carried, Reacting, Egg]);
}
#[test]
fn every_choice_is_answered_in_the_time_machine_and_in_games() {
    choose(&[Days, Evening, Meal, Game, Sign]);
}
#[test]
fn every_choice_is_answered_in_quiet_company() {
    choose(&[Quiet]);
}

/// So many pictures at sixty a second.
fn pictures(l: &mut Life, n: usize) {
    (0..n).for_each(|_| l.step(1.0 / 60.0));
}
/// A short poke; or it is picked up, carried a little way and put down again. None: there is nothing to take hold of.
fn touches(l: &mut Life, lifts: bool) -> Option<()> {
    let q = l.belly();
    l.p.pointer(Pointer::Down(q)).then_some(())?;
    pictures(l, 6);
    if lifts {
        for i in 1..=20 {
            l.p.pointer(Pointer::Move(q - Vec2::new(3.0, 13.0) * i as f32));
            pictures(l, 1);
        }
        pictures(l, 20);
        l.p.pointer(Pointer::Move(q - Vec2::new(60.0, 40.0)));
        pictures(l, 20);
        l.p.pointer(Pointer::Up(q - Vec2::new(60.0, 40.0)));
    } else {
        l.p.pointer(Pointer::Up(q));
    }
    Some(())
}
/// It is picked up, carried to this place of the desktop, held still there for a moment, and let go.
fn carries(l: &mut Life, to: Vec2) {
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of, it does {}", l.p.doing());
    for i in 1..=25 {
        l.p.pointer(Pointer::Move(q.lerp(to, i as f32 / 25.0)));
        pictures(l, 1);
    }
    pictures(l, 30);
    l.p.pointer(Pointer::Up(to));
}
/// How often it has begun with this.
fn times(l: &Life, what: &str) -> usize {
    l.did.iter().filter(|d| d.1 == what).count()
}
/// For how many seconds in all it did this.
fn spent(l: &Life, what: &str) -> f64 {
    let ends = l.did.iter().skip(1).map(|d| d.0).chain([l.now.unix]);
    l.did.iter().zip(ends).filter(|(d, _)| d.1 == what).map(|(d, end)| end - d.0).sum()
}
/// Which sign it holds.
fn sign(l: &mut Life) -> Option<u32> {
    fn find(items: &[Item]) -> Option<u32> {
        items.iter().find_map(|i| match i {
            Item::Do { id, ticked: true, .. } if (id::SIGN..id::SIGN + 14).contains(id) => Some(*id),
            Item::Sub { items, .. } => find(items),
            _ => None,
        })
    }
    find(&l.p.menu())
}

/// All that people can want with it, and what it does then.
const WANTED: [(u32, &str); 9] =
    [(id::EAT + 1, "feed"), (id::ROPE, "rope"), (id::CATCH, "catch"), (id::DO, "gym"), (id::SIT, "sit"), (id::QUIET, "brood"), (id::BED, "sleep"), (id::SIGN + 7, "sign"), (id::SIGN_DOWN, "")];

/// They have chosen `what`. Within the next seconds it does that, once; a sitting together lasts its five minutes, whatever
/// comes between. (`meals`: so many it had had before.)
fn keeps_its_word(l: &mut Life, what: u32, does: &str, meals: u32) -> bool {
    pictures(l, 60 * 14);
    match does {
        "" => sign(l).is_none() && l.p.doing() != "sign",
        "sign" => sign(l) == Some(what) && l.p.doing() == "sign",
        "feed" => times(l, does) == 1 && (l.p.doing() == "feed" || l.p.memory.meals == meals + 1),
        "brood" => l.p.doing() == "brood",
        "sleep" => {
            l.go(BED);
            l.p.asleep()
        }
        "sit" => {
            l.go(340.0);
            spent(l, does) > 299.0
        }
        _ => times(l, does) == 1,
    }
}

/// What people have chosen is done, even if a finger comes in between, whatever it has to do first for that: put its sign
/// away, turn it round, get out of bed, jump out from behind the edge of the screen, leave the middle of a game. It answers
/// to the finger, to the end, and then it goes on with what they want; once.
#[test]
fn a_finger_in_between_costs_nobody_what_has_been_chosen() {
    let mut l = Life::new(at(0, 15, 0));
    let mut lost = vec![];
    // From where, how long it is on its way from there, and how often to try in that time (pictures).
    for (from, long, step) in [("a sign", 100, 6), ("a sign beside its egg", 100, 6), ("its bed", 300, 25), ("the edge", 150, 15), ("its egg", 60, 10), ("rope", 60, 15), ("catch", 60, 15), ("nothing", 30, 10)] {
        for (what, does) in WANTED.into_iter().filter(|w| offered(w.0)) {
            if !from.starts_with("a sign") && what == id::SIGN_DOWN || from == "its bed" && what == id::BED || from == does {
                continue;
            }
            for (after, lifts) in (0..long).step_by(step).flat_map(|n| [(n, false), (n, true)]) {
                match from {
                    "a sign" => bring(&mut l, Sign),
                    "a sign beside its egg" => {
                        bring(&mut l, Quiet);
                        l.p.command(id::SIGN);
                        l.go(8.0);
                        assert_eq!((sign(&mut l), l.p.brooding().is_some()), (Some(id::SIGN), true), "{:?}", l.did);
                    }
                    "its bed" => {
                        bring(&mut l, Nap);
                        l.go(BED);
                        assert!(l.p.asleep());
                    }
                    "the edge" => {
                        l.again(at(0, 15, 0), None);
                        l.p.spot.x = 1870.0;
                        l.p.come_home();
                        l.p.play(gaga_core::acts::by_name("edge", "right").unwrap(), 0.0);
                        l.go(5.0);
                    }
                    "its egg" => bring(&mut l, Quiet),
                    "rope" | "catch" => {
                        bring(&mut l, Awake);
                        l.p.command(if from == "rope" { id::ROPE } else { id::CATCH });
                        l.go(5.0);
                        assert_eq!(l.p.doing(), from);
                    }
                    _ => bring(&mut l, Awake),
                }
                l.forget();
                let meals = l.p.memory.meals;
                l.p.command(what);
                pictures(&mut l, after);
                let touched = touches(&mut l, lifts).is_some();
                let answers = l.did.last().filter(|d| d.1 == "react").map(|d| d.0);
                let done = keeps_its_word(&mut l, what, does, meals);
                // Its answer is not cut short for that.
                let short = answers.and_then(|t| l.did.iter().find(|d| d.0 > t).map(|d| d.0 - t)).filter(|t| *t < 0.8);
                if !done || short.is_some() {
                    lost.push(format!("{what} from {from}, {} after {after} pictures ({touched}): {short:?} {:?}", if lifts { "lifted" } else { "poked" }, l.did.iter().map(|d| d.1).collect::<Vec<_>>()));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{} times: {lost:#?}", lost.len());
}

/// They have chosen something, and then carry it to the edge of the screen before it could begin, and let go of it there,
/// where it hides. What they have chosen comes first: out it jumps for that. When it is done it goes back behind its edge.
#[test]
fn carried_off_to_the_edge_it_does_first_what_has_been_chosen() {
    let mut l = Life::new(at(0, 15, 0));
    let (mut lost, mut hid) = (vec![], 0);
    for x in [1912.0, 8.0] {
        for (what, does) in WANTED.into_iter().filter(|w| offered(w.0)) {
            for after in (0..48).step_by(6) {
                bring(&mut l, Sign);
                l.forget();
                let meals = l.p.memory.meals;
                l.p.command(what);
                pictures(&mut l, after);
                carries(&mut l, Vec2::new(x, 700.0));
                let done = keeps_its_word(&mut l, what, does, meals);
                hid += l.did("edge") as usize;
                if !done {
                    lost.push(format!("{what}, carried to {x} after {after} pictures: {:?}", l.did.iter().map(|d| d.1).collect::<Vec<_>>()));
                }
                // Fed and at leisure it is back where they have hidden it.
                if does == "feed" && l.did("edge") {
                    l.p.world = there(30.0);
                    l.p.pointer(Pointer::Move(Vec2::new(900.0, 100.0)));
                    l.go(200.0);
                    assert_eq!(l.p.doing(), "edge", "{:?}", l.did);
                }
            }
        }
    }
    assert!(lost.is_empty(), "{} times: {lost:#?}", lost.len());
    assert!(hid > 30, "only {hid} times did it hide at all: that proves nothing");
}

/// Unless they have thought better of it: the last choice counts, and what was chosen before it does not come later on. A
/// picture of it is no other choice.
#[test]
fn a_new_choice_takes_the_place_of_the_one_before() {
    let mut l = Life::new(at(0, 15, 0));
    for (then, does) in [(id::ROPE, "rope"), (id::SIGN_DOWN, "react"), (id::SIGN + 7, "sign"), (id::NOW, "react"), (id::HOURS, "react"), (id::COPY, "feed")] {
        for after in [3, 20, 40, 60, 80] {
            bring(&mut l, Sign);
            if then == id::NOW {
                l.p.command(id::HOURS);
                l.go(3.0);
            }
            l.forget();
            l.p.command(id::EAT);
            pictures(&mut l, 20);
            touches(&mut l, false).expect("nothing to take hold of");
            pictures(&mut l, after);
            assert_eq!((times(&l, "feed"), times(&l, "react")), (0, 1), "{:?}", l.did);
            l.p.command(then);
            if then == id::COPY {
                l.p.copied(gaga_core::portrait::Copied::Clipboard);
            }
            pictures(&mut l, 60 * 20);
            assert_eq!(times(&l, "feed"), (then == id::COPY) as usize, "{then} after {after} pictures: {:?}", l.did);
            assert!(times(&l, does) == 1 || does == "sign" && sign(&mut l) == Some(then), "{then} after {after} pictures: {:?}", l.did);
        }
    }
}

/// Put away is put away: while it claps the dust off its wings nobody can poke the sign out of it again.
#[test]
fn the_sign_does_not_come_back_by_a_finger() {
    let mut l = Life::new(at(0, 15, 0));
    for after in (42..100).step_by(4) {
        bring(&mut l, Sign);
        l.p.command(id::SIGN_DOWN);
        pictures(&mut l, after);
        touches(&mut l, false).expect("nothing to take hold of");
        for i in 0..240 {
            pictures(&mut l, 1);
            assert_eq!(sign(&mut l), None, "poked after {after} pictures, {i} later it holds it again");
        }
    }
}

/// Quitting and hiding work always, at once or after a wave: whatever it does, also when the program never heard that
/// the button of the mouse was let go.
#[test]
fn it_goes_when_it_is_told_to_whatever_it_does() {
    let mut l = Life::new(at(0, 15, 0));
    for s in STATES {
        for (id, ask) in [(id::QUIT, Ask::Quit), (id::HIDE, Ask::Hide)] {
            bring(&mut l, s);
            l.forget();
            l.p.command(id);
            l.go(3.0);
            assert!(l.asked.contains(&ask), "{s:?}: {ask:?} was chosen, it does {} and asked for {:?}", l.p.doing(), l.asked);
        }
    }
}

/// People choose a game, are called away, and the pointer lies where it lay. The game waits a while, not all night.
#[test]
fn a_game_nobody_plays_is_over_after_a_while() {
    let mut l = Life::new(at(0, 21, 50));
    for id in [id::ROPE, id::CATCH, id::EAT] {
        l.again(at(0, 21, 50), None);
        l.p.pointer(Pointer::Move(l.p.spot - Vec2::new(0.0, 60.0)));
        l.p.command(id);
        l.go(20.0);
        for i in 0..2400 {
            l.p.world = there(20.0 + i as f32 / 4.0);
            l.step(0.25);
        }
        assert!(!matches!(l.p.doing(), "rope" | "catch" | "feed"), "{id}: ten minutes later it still does {}", l.p.doing());
        l.quick(HOUR, 1.0);
        assert!(l.p.asleep(), "{id}: at bedtime it does {}", l.p.doing());
    }
}

/// The very first evening is as good as any: it comes out of the egg, whatever else happens, once, and stays up a while
/// with the people it has just met.
#[test]
fn it_hatches_once_whatever_happens_meanwhile() {
    let mut l = Life::new(at(0, 23, 40));
    for id in ALL {
        l.again(at(0, 23, 40), Some("mood 70\n"));
        l.p.memory.born = 0.0;
        l.p.begin();
        l.go(2.0);
        if !matches!(id, id::QUIT | id::HIDE) {
            l.p.command(id);
        }
        let mut born = 0.0;
        for i in 0..240 {
            // Pinches, and a film for a minute.
            if i % 7 == 3 {
                let q = l.belly();
                l.p.pointer(Pointer::Down(q));
                l.go(0.25);
                l.p.pointer(Pointer::Up(q));
            }
            l.p.world.hush = (40..100).contains(&i);
            l.step(1.0);
            if born > 0.0 {
                assert_eq!(l.p.memory.born, born, "{id}: it hatches twice");
            }
            born = l.p.memory.born;
        }
        assert!(born > 0.0, "{id}: it never hatches, it does {}", l.p.doing());
    }
}
