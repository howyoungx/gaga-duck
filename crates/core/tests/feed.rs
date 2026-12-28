//! Meals: whoever feeds it, however badly, it is fed.
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::pet::{Area, Ask, Pet, Pointer};
use gaga_core::props::food::{favourite, NAMES};
use gaga_core::util::Now;

const NOON: Now = Now { unix: 1_800_273_600.0, hour: 12, minute: 0, month: 1, day: 18, weekday: 1 };

fn pet() -> Pet {
    let mut p = Pet::new(3, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 1.0 }];
    p.spot = Vec2::new(800.0, 700.0);
    p.memory.born = NOON.unix - 1e6;
    p.begin();
    p.mood.level = 50.0;
    p
}

/// Gives it the food; `hands` is called before every step with the seconds since. Returns how long the act went on.
fn meal(p: &mut Pet, food: usize, hands: impl FnMut(&mut Pet, f32)) -> f32 {
    meal_at(p, food, NOON, hands)
}
fn meal_at(p: &mut Pet, food: usize, begin: Now, mut hands: impl FnMut(&mut Pet, f32)) -> f32 {
    p.play(acts::by_name("feed", &food.to_string()).unwrap(), 0.2);
    let mut t = 0.0;
    while p.doing() == "feed" {
        assert!(t < 40.0, "{} is never finished", NAMES[food]);
        hands(p, t);
        t += 1.0 / 60.0;
        p.tick(1.0 / 60.0, begin.later(t as f64));
        if (t * 60.0) as usize % 7 == 0 {
            let f = p.frame();
            for c in [f.body, f.air] {
                let rows = (0..c.w).flat_map(|x| [(x, 0), (x, c.h - 1)]);
                let edge = rows.chain((0..c.h).flat_map(|y| [(0, y), (c.w - 1, y)]));
                assert!(edge.into_iter().all(|(x, y)| c.px[y * c.w + x][3] == 0), "{}: cut off at {t:.2} s", NAMES[food]);
            }
        }
    }
    t
}

#[test]
fn it_helps_itself_when_nobody_feeds_it() {
    for food in 0..NAMES.len() {
        let mut p = pet();
        let (secs, best) = (meal(&mut p, food, |_, _| {}), favourite(p.memory.born) == food);
        let up = p.mood.level - 50.0;
        println!("{}: {secs:.1} s, mood +{up:.1}", NAMES[food]);
        assert!((8.0..17.0).contains(&secs));
        assert_eq!(p.memory.meals, 1);
        assert!((up - if best { 24.0 } else { 18.0 }).abs() < 1.5, "{up}");
        assert!(p.asks().iter().any(|a| matches!(a, Ask::Save)));
        assert!(p.spot.distance(Vec2::new(800.0, 700.0)) < 0.4 * p.unit(), "it does not go home");
    }
}

#[test]
fn a_press_on_the_food_gives_it() {
    let mut p = pet();
    let mut fed = 0.0;
    meal(&mut p, 0, |p, t| {
        let at = p.spot + Vec2::new(1.6, -1.6) * p.unit();
        p.pointer(Pointer::Move(at));
        if (0.7..0.8).contains(&t) {
            p.pointer(Pointer::Down(at));
            p.pointer(Pointer::Up(at));
        }
        if p.memory.meals == 0 {
            fed = t;
        }
    });
    assert!(fed < 5.0, "it waited {fed} s");
}

/// Is it saying one of its lines for this occasion?
fn says(p: &Pet, what: Say) -> bool {
    p.words().is_some_and(|w| lines(what).iter().any(|l| l.0 == w))
}

/// Whatever a meal is worth, it is eaten as if it were the first; and once it has had enough, it says so.
#[test]
fn it_eats_one_after_the_other_until_it_is_full() {
    let mut p = pet();
    let (mut at, mut hics) = (0.0, vec![]);
    for i in 0.. {
        assert!(i < 20, "it is never full");
        let (begin, was) = (NOON.later(at), p.mood.level);
        let full = p.mood.full(begin);
        let (mut thanks, mut hic) = (false, false);
        let long = meal_at(&mut p, i % NAMES.len(), begin, |p, _| {
            thanks |= says(p, Say::Full);
            hic |= says(p, Say::Hiccup);
        });
        println!("{i}: {long:.1} s, full {full}, hiccups {hic}");
        assert!(thanks == full && p.memory.meals as usize == i + !full as usize);
        assert!(if full { long < 5.0 } else { long > 7.5 }, "{long} s");
        if hic {
            hics.push(i);
        }
        if full {
            assert!(p.mood.level < was + 0.1, "what it pushes back is worth nothing");
            break;
        }
        // It feels all of that before the next one comes.
        (0..480).for_each(|k| p.tick(1.0 / 60.0, begin.later((long + k as f32 / 60.0) as f64)));
        at += long as f64 + 8.0;
    }
    // Three within two minutes give it the hiccups: of these it speaks once in ten minutes.
    assert_eq!(hics, if p.memory.meals < 3 { vec![] } else { vec![2] });
}

#[test]
fn without_any_heart_left_it_takes_one_bite() {
    for food in 0..NAMES.len() {
        let mut p = pet();
        p.mood.set(0.0);
        let (mut most, mut heard) = (0.0f32, false);
        let secs = meal(&mut p, food, |p, _| {
            most = most.max(p.pose().at.y);
            heard |= says(p, Say::Rescued) || says(p, Say::Favourite);
        });
        println!("{}: {secs:.1} s, mood {:.1}", NAMES[food], p.mood.level);
        assert!(heard && p.memory.meals == 1 && p.mood.level > 9.0);
        assert!(most < 0.25, "it hops for joy: {most}");
    }
}

#[test]
fn its_belly_is_round_for_a_while() {
    let mut p = pet();
    assert_eq!(p.mood.plump(), 0.0);
    let mut at = meal(&mut p, 1, |_, _| {}) as f64;
    // How round it is by then, and how far that goes into the picture.
    let mut by = |until: f64| {
        while at < until {
            at += 0.25;
            p.tick(0.25, NOON.later(at));
        }
        (p.mood.plump(), p.pose().breath)
    };
    let (now, soon, later) = (by(20.0), by(310.0), by(630.0));
    assert!(now.0 > 0.95 && now.1 > 6.0, "{now:?}");
    assert!((0.4..0.6).contains(&soon.0), "{soon:?}");
    assert!(later.0 == 0.0 && later.1 < 4.0, "{later:?}");
}

#[test]
fn a_meal_cut_short_is_put_away() {
    // A lettuce: nothing else is as green as that.
    let green = |p: &mut Pet| {
        let f = p.frame();
        let leafy = |q: &&[u8; 4]| q[1] as i32 > 30 + q[0].max(q[2]) as i32;
        [f.body, f.air].iter().map(|c| c.px.iter().filter(leafy).count()).sum::<usize>()
    };
    // It hangs in the air; then it goes in, and shreds fly.
    for secs in [0.6, 1.9] {
        let mut p = pet();
        p.play(acts::by_name("feed", "3").unwrap(), 0.2);
        let mut t = 0.0;
        let mut go = |p: &mut Pet, until: f32| while t < until {
            let at = p.spot + Vec2::new(1.5, -1.2) * p.unit();
            p.pointer(Pointer::Move(at));
            if (0.7..0.8).contains(&t) {
                p.pointer(Pointer::Down(at));
                p.pointer(Pointer::Up(at));
            }
            t += 1.0 / 60.0;
            p.tick(1.0 / 60.0, NOON.later(t as f64));
        };
        go(&mut p, secs);
        let before = green(&mut p);
        p.play(acts::by_name("idle", "").unwrap(), 0.35);
        go(&mut p, secs + 0.4);
        assert!(before > 300 && green(&mut p) == 0, "cut short after {secs} s: {before} and {}", green(&mut p));
    }
}

#[test]
fn food_that_is_waved_about_is_none_of_its_business() {
    let mut p = pet();
    let mut heard = false;
    meal(&mut p, 5, |p, t| {
        let wave = if t < 3.0 { Vec2::new(1.7 + 0.2 * (t * 9.0).cos(), -1.0 + 0.6 * (t * 9.0).sin()) } else { Vec2::new(0.5, -1.2) };
        p.pointer(Pointer::Move(p.spot + wave * p.unit()));
        heard |= t < 3.0 && says(p, Say::Smells);
    });
    assert!(heard && p.memory.meals == 1);
}

/// What it says while it waits can be read, however soon it is fed after that: the last letter is there after less than a second,
/// and one more second passes before the bubble begins to go. For that it comes a little later than without a word.
#[test]
fn what_it_says_while_it_waits_can_be_read() {
    /// Until the last letter stands, for reading, and for going.
    const LONG: f32 = 0.92 + 1.0 + 0.22;
    /// Where people hold the food until it speaks, and so many seconds after that; when they press on it then; and when it comes
    /// by itself, if they do not feed it.
    type Hands = (&'static str, fn(f32) -> [f32; 2], fn(f32) -> [f32; 2], Option<f32>, Option<f32>);
    let beside: fn(f32) -> [f32; 2] = |_| [1.6, -1.2];
    let given: fn(f32) -> [f32; 2] = |_| [0.45, -1.2];
    let hands: [Hands; 9] = [
        ("nobody there", |_| [9.0, 9.0], |_| [9.0, 9.0], None, Some(3.0)),
        ("held beside it", beside, beside, None, Some(3.0)),
        ("held far away", |_| [2.1, -2.5], |_| [2.1, -2.5], None, Some(6.0)),
        ("pressed at once", beside, beside, Some(0.05), None),
        ("pressed soon", beside, beside, Some(0.5), None),
        ("pressed later", beside, beside, Some(1.2), None),
        ("brought to it", beside, given, None, None),
        ("waved about, then brought to it", |t| [1.7 + 0.2 * (t * 9.0).cos(), -1.0 + 0.6 * (t * 9.0).sin()], given, None, None),
        ("taken away and back", beside, |t| if t < 0.6 { [2.1, 0.2] } else { [0.45, -1.2] }, None, None),
    ];
    let mut bad = vec![];
    for (name, before, after, press, own) in hands {
        let (mut spoke, mut least, mut last) = (0, f32::MAX, 0.0f32);
        for n in 0..24 {
            let food = n % NAMES.len();
            let (mut p, mut t) = (pet(), 0.0);
            p.rng = gaga_core::util::Rng::new(n as u64);
            p.play(acts::by_name("feed", &food.to_string()).unwrap(), 0.2);
            // When the words come and go, and when it sets out for the food.
            let (mut from, mut to, mut sets_out) = (None, 0.0, None);
            while p.doing() == "feed" {
                if says(&p, Say::Smells) {
                    (from, to) = (from.or(Some(t)), t);
                }
                if p.spot != Vec2::new(800.0, 700.0) {
                    sets_out = sets_out.or(Some(t));
                }
                let u = from.map(|f| t - f);
                let [x, y] = u.map_or_else(|| before(t), after);
                let at = p.spot + Vec2::new(x, y) * p.unit();
                p.pointer(Pointer::Move(at));
                if press.zip(u).is_some_and(|(x, u)| u >= x && u < x + 0.1) {
                    p.pointer(Pointer::Down(at));
                    p.pointer(Pointer::Up(at));
                }
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, NOON.later(t as f64));
            }
            assert_eq!(p.memory.meals, 1);
            let late = own.zip(sets_out).map_or(0.0, |(own, out)| out - own);
            if let Some(from) = from {
                spoke += 1;
                (least, last) = (least.min(to - from), last.max(late));
                if to - from < LONG - 0.03 || late > 1.5 {
                    bad.push(format!("{name}, {}, {n}: the words stand for {:.2} s, and it comes {late:.2} s later", NAMES[food], to - from));
                }
            } else if late > 0.06 {
                bad.push(format!("{name}, {}, {n}: it comes {late:.2} s later without a word", NAMES[food]));
            }
        }
        println!("{name}: speaks {spoke} times in 24, for {least:.2} s at least, and then it comes up to {last:.2} s later");
        if spoke == 0 {
            bad.push(format!("{name}: it never speaks"));
        }
    }
    assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
}

/// Fed as soon as it has begun to speak, and then sent away at once: what it says last is goodbye, and not how that smells.
#[test]
fn it_says_goodbye_with_food_in_its_beak() {
    use gaga_core::menu::id;
    for (what, words) in [(id::HIDE, Say::Hiding), (id::QUIT, Say::Bye)] {
        let mut spoke = 0;
        for n in 0..12 {
            let mut p = pet();
            p.rng = gaga_core::util::Rng::new(n);
            p.play(acts::by_name("feed", "0").unwrap(), 0.2);
            let (mut fed, mut said) = (None, vec![]);
            for i in 0..600 {
                let t = i as f32 / 60.0;
                let at = p.spot + Vec2::new(1.6, -1.2) * p.unit();
                p.pointer(Pointer::Move(at));
                if fed.is_none() && says(&p, Say::Smells) {
                    fed = Some(t);
                    p.pointer(Pointer::Down(at));
                    p.pointer(Pointer::Up(at));
                }
                if fed.is_some_and(|f| t >= f + 0.4) && p.doing() == "feed" {
                    p.command(what);
                }
                p.tick(1.0 / 60.0, NOON.later(t as f64));
                if p.doing() == "bye" {
                    said.extend(p.words().map(str::to_string));
                }
            }
            if fed.is_some() {
                spoke += 1;
                assert!(said.len() > 20 && said.iter().skip(2).all(|w| lines(words).iter().any(|l| l.0 == w)), "{words:?}: {said:?}");
            }
        }
        assert!(spoke > 2);
    }
}

/// Nor do these words hide any of the food, wherever that hangs when it begins to speak and however soon it is given after that.
/// (The shrimp it throws up into the air, right to where they are.)
#[test]
fn what_it_says_does_not_hide_the_food() {
    let mut bad = vec![];
    for food in 0..NAMES.len() {
        for (x, y, press) in [(0.0, -2.5, None), (0.6, -2.4, None), (-0.6, -2.4, None), (0.0, -2.5, Some(0.05)), (1.6, -1.2, Some(0.05)), (1.6, -1.2, Some(0.6))] {
            // (It does not always speak.)
            let most = (0..20).find_map(|n| {
                let (mut p, mut t) = (pet(), 0.0);
                p.rng = gaga_core::util::Rng::new(n);
                p.play(acts::by_name("feed", &food.to_string()).unwrap(), 0.2);
                let (mut from, mut most) = (None, 0);
                while p.doing() == "feed" && t < 7.0 {
                    let at = p.spot + Vec2::new(x, y) * p.unit();
                    p.pointer(Pointer::Move(at));
                    if press.zip(from).is_some_and(|(x, f)| t >= f + x && t < f + x + 0.1) {
                        p.pointer(Pointer::Down(at));
                        p.pointer(Pointer::Up(at));
                    }
                    t += 1.0 / 60.0;
                    p.tick(1.0 / 60.0, NOON.later(t as f64));
                    if says(&p, Say::Smells) {
                        from = from.or(Some(t));
                        if (t * 60.0) as usize % 5 == 0 {
                            // The paper of the bubble, with something of the duck or its food under it. (Its tail may touch a cheek.)
                            let f = p.frame();
                            let paper = |q: &[u8; 4]| q[3] == 255 && q[0] > 250 && q[1] > 240 && q[2] > 215;
                            most = most.max(f.air.px.iter().zip(&f.body.px).filter(|(a, b)| paper(a) && b[3] > 200).count());
                        }
                    }
                }
                from.map(|_| most)
            });
            println!("{}, held at {x} {y}, given after {press:?} s: {most:?} pixels are hidden", NAMES[food]);
            if most.is_none_or(|n| n > 150) {
                bad.push((NAMES[food], x, y, press, most));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn teasing_and_pinching_do_not_stop_it() {
    // The food is snatched away again and again, then somebody will not let go of its cheek.
    let mut p = pet();
    let secs = meal(&mut p, 3, |p, t| {
        let (u, unit) = (p.spot, p.unit());
        let near = (t * 1.6).fract() < 0.5;
        let at = if t < 9.0 { Vec2::new(if near { 0.5 } else { 1.9 }, -1.2) } else { Vec2::new(0.42, -1.08) };
        p.pointer(Pointer::Move(u + at * unit));
        if t > 10.0 && (t * 4.0).fract() < 0.1 {
            p.pointer(Pointer::Down(u + at * unit));
        }
    });
    assert!(p.memory.meals == 1, "{secs}");
}

/// No screen gives steps of equal length: a moment that is asked for with the wrong one passes twice, or never.
#[test]
fn a_meal_counts_once_however_uneven_the_steps() {
    for n in 0..60 {
        let food = n % NAMES.len();
        let (mut p, mut t, mut dice) = (pet(), 0.0, n);
        p.play(acts::by_name("feed", &food.to_string()).unwrap(), 0.2);
        while p.doing() == "feed" {
            dice = (dice * 1_103 + 12_289) % 65_521;
            let dt = 0.010 + 0.040 * (dice % 100) as f32 / 100.0;
            t += dt;
            p.tick(dt, NOON.later(t as f64));
        }
        assert_eq!(p.memory.meals, 1, "{}, {n}", NAMES[food]);
    }
}
