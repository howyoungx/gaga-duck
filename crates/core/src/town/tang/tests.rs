use super::*;
use crate::town::tang::msg::*;

fn pond() -> Tang {
    let mut t = Tang::new("", 5, Now::default());
    t.tick(1e12, 0.016);
    t.greets(77);
    assert_eq!(t.tells().unwrap()[..3], [HELLO, V, 1]);
    t.hear(&[1.0, 1.0, 0.0, 1e12, 9.0]);
    for k in 0..20 {
        t.hear(&[11.0, k as f64, 1.0, k as f64, 5.0, (k % 9) as f64, (k % 3) as f64, 0.0, 50.0 + 45.0 * k as f64, 100.0 + 30.0 * k as f64, 0.0]);
    }
    t
}
fn runs(t: &mut Tang, from: f64, secs: f32) -> f64 {
    let n = (secs * 60.0) as usize;
    (1..=n).for_each(|i| t.tick(from + i as f64 * 1000.0 / 60.0, 1.0 / 60.0));
    from + n as f64 * 1000.0 / 60.0
}

#[test]
fn nothing_that_comes_in_can_hurt() {
    let mut t = pond();
    let mut r = Rng::new(3);
    let odd = [f64::NAN, f64::INFINITY, -1.0, 0.5, 1e300, 21.0, 20.0, 1e12, 0.0, 3.0];
    for i in 0..60000 {
        let m: Vec<f64> = (0..r.below(12)).map(|k| if k == 0 { r.below(14) as f64 } else if r.chance(0.2) { odd[r.below(odd.len())] } else { let n = *r.pick(&[2, 21, 64, 801]); r.below(n) as f64 }).collect();
        t.hear(&m);
        if i % 40 == 0 {
            t.tick(1e12 + i as f64, 0.016);
            t.pointer(r.below(4) as u32, vec2(r.range(-50.0, 700.0), r.range(-50.0, 500.0)));
            t.seen();
            t.line();
        }
    }
    while let Some(m) = t.tells() {
        assert!(!m.is_empty() && m.len() <= 9, "{m:?}");
    }
}

#[test]
fn a_cheek_that_somebody_draws_is_drawn_and_springs_back() {
    let mut t = pond();
    t.hear(&[5.0, 3.0, 8.0, 0.0, 40.0, 10.0, 1e12]);
    t.hear(&[5.0, 3.0, 9.0, 1.0, -40.0, 10.0, 1e12]);
    runs(&mut t, 1e12, 0.5);
    let far = |t: &Tang| t.ones[3].as_ref().unwrap().soft.pinches.iter().filter(|p| p.held).map(|p| p.pull.x.x).collect::<Vec<_>>();
    let both = far(&t);
    assert!(both.len() == 2 && both.iter().any(|x| *x > 0.3) && both.iter().any(|x| *x < -0.3), "{both:?}");
    t.hear(&[6.0, 3.0, 8.0, 0.0, 1e12]);
    runs(&mut t, 1e12 + 500.0, 0.05);
    assert_eq!(far(&t).len(), 1);
    // Whoever holds the other one has gone without a word.
    runs(&mut t, 1e12 + 3000.0, 1.0);
    assert!(far(&t).is_empty());
}

#[test]
fn its_own_does_at_once_what_people_want() {
    let mut t = pond();
    let v = t.view;
    let p = vec2(v.left + 9.3 * v.unit, v.top + 7.6 * v.deep);
    t.pointer(1, p);
    t.pointer(2, p);
    let m = t.tells().unwrap();
    assert!(m[0] == WALK && m[1] == 930 && (m[2] - 760).abs() < 2, "{m:?}");
    runs(&mut t, 1e12, 0.5);
    assert!(t.ones[0].as_ref().unwrap().at.x > 1.0);
}

#[test]
fn who_does_not_leap_trips_and_all_fall() {
    let mut t = pond();
    t.hear(&[9.0, 1.0, 1e12 + 1000.0, 0.0, 1.0]);
    runs(&mut t, 1e12, 3.0);
    let told: Vec<_> = std::iter::from_fn(|| t.tells()).collect();
    assert_eq!(told, [vec![TRIP, 1, 1]]);
    assert!(t.line().unwrap().1.iter().all(|p| p.is_finite()));
    t.hear(&[10.0, 1.0, 0.0, 1.0, 1e12]);
    assert!(t.rope.as_ref().unwrap().over.is_some() && t.words(0) != "");
    runs(&mut t, 1e12 + 3000.0, 3.0);
    assert!(t.rope.is_none());
}

#[test]
fn everybody_gets_a_picture_and_its_own_first() {
    let mut t = pond();
    t.looks(View { unit: 36.0, deep: 30.0, ..t.view }, 2.0);
    let mut all: Vec<usize> = Vec::new();
    while let Some((k, c)) = t.draw() {
        assert!(c.px.iter().any(|p| p[3] == 255) && c.px[..c.w].iter().all(|p| p[3] == 0), "{k}");
        all.push(k);
    }
    assert_eq!(all[0], 0);
    all.sort_unstable();
    assert_eq!(all, (0..=20).collect::<Vec<_>>());
}

// ---- two computers, one pond ----

const T: f64 = 1e12;
type Told = Vec<(f64, Vec<f64>)>;

/// The same words at the same time, on a computer that draws `pace` pictures a second; `look` once for every picture.
fn plays_on(pace: f64, stand: &[[i32; 4]], told: &Told, secs: f64, mut look: impl FnMut(&Tang, f64)) -> Tang {
    let mut t = films::pond(stand, stand.len() - 1);
    let mut next = 0;
    for i in 1..=(secs * pace) as usize {
        let now = T + i as f64 * 1000.0 / pace;
        while next < told.len() && T + told[next].0 <= now {
            t.hear(&told[next].1);
            next += 1;
        }
        t.tick(now, (1.0 / pace) as f32);
        t.cues();
        look(&t, (now - T) / 1000.0);
    }
    t
}
fn both<R: PartialEq + std::fmt::Debug>(f: impl Fn(f64) -> R) -> R {
    let [a, b] = [60.0, 20.0].map(f);
    assert_eq!(a, b);
    a
}
fn walk(who: usize, from: [f64; 2], to: [f64; 2], t: f64) -> Vec<f64> {
    vec![WALK as f64, who as f64, from[0], from[1], to[0], to[1], T + t]
}
/// Everything anybody has said, in order.
fn talk(said: &mut Vec<(usize, &'static str)>, t: &Tang) {
    for k in 0..=BOX {
        let w = t.words(k);
        if !w.is_empty() && said.iter().rev().find(|s| s.0 == k).is_none_or(|s| s.1 != w) {
            said.push((k, w));
        }
    }
}
fn by_who(mut said: Vec<(usize, &'static str)>) -> Vec<(usize, &'static str)> {
    said.sort_by_key(|s| s.0);
    said
}

#[test]
fn whoever_comes_comes_backwards_and_two_have_looked() {
    let stand = [[330, 330, 2, 2], [470, 200, 0, 1], [800, 600, 4, 2], [900, 700, 0, 2]];
    let told: Told = vec![(500.0, vec![HERE as f64, 5.0, 1.0, 3.0, 9.0, 3.0, 2.0, 0.0, 170.0, 300.0, 1.0])];
    both(|pace| {
        let (mut said, mut turned) = (Vec::new(), 0.0f32);
        let t = plays_on(pace, &stand, &told, 5.0, |t, s| {
            talk(&mut said, t);
            if let Some(o) = t.ones[5].as_ref().filter(|_| (0.9..1.8).contains(&s)) {
                turned = turned.min(o.pose.yaw);
            }
        });
        assert!(turned < -0.9, "it came with its face to us: {turned}");
        let o = t.ones[5].as_ref().unwrap();
        assert!(o.place().distance(vec2(1.7, 3.0)) < 0.05 && said.contains(&(5, words::line("tang.comes", 7 + 3 + 5))), "{said:?}");
        let looked: Vec<usize> = (0..SEATS).filter(|k| t.ones[*k].as_ref().is_some_and(|o| o.aside.is_some())).collect();
        assert_eq!(looked, [0, 1]);
        said
    });
}

#[test]
fn two_run_into_each_other_and_a_third_one_has_to_go_too() {
    let stand = [[180, 400, 0, 2], [480, 400, 3, 2], [600, 400, 0, 1], [900, 700, 5, 2]];
    let told: Told = vec![(300.0, walk(0, [180.0, 400.0], [470.0, 400.0], 300.0))];
    both(|pace| {
        let mut said = Vec::new();
        let mut hit = Vec::new();
        let mut calm = f64::NAN;
        let t = plays_on(pace, &stand, &told, 4.0, |t, s| {
            talk(&mut said, t);
            for k in 0..=BOX {
                if t.ones[k].as_ref().is_some_and(|o| o.hit.is_some_and(|h| h.0 <= t.now)) && !hit.contains(&k) {
                    hit.push(k);
                    calm = s;
                }
            }
            let [a, b, c] = [0, 1, 2].map(|k| t.ones[k].as_ref().unwrap().place());
            if hit.len() == 3 && s > calm + 0.62 {
                assert!(a.distance(b) > 0.93 && b.distance(c) > 0.93, "{s}: {a} {b} {c}");
            }
        });
        assert_eq!((hit.len(), hit[2], t.words(3)), (3, 2, ""));
        assert_eq!(said.iter().filter(|s| s.0 < 2).count(), 2, "{said:?}");
        by_who(said)
    });
}

#[test]
fn the_cheek_goes_back_and_whoever_drew_at_it_sits_down() {
    let stand = [[368, 408, 0, 2], [500, 400, 2, 2], [900, 700, 0, 1]];
    let told: Told = vec![
        (300.0, vec![PULL as f64, 1.0, 0.0, 1.0, -30.0, 5.0, T]), (700.0, vec![PULL as f64, 1.0, 0.0, 1.0, -58.0, 5.0, T]), (1600.0, vec![DROP as f64, 1.0, 0.0, 1.0, T]),
    ];
    both(|pace| {
        let mut said = Vec::new();
        let mut held = false;
        let t = plays_on(pace, &stand, &told, 5.0, |t, s| {
            talk(&mut said, t);
            held |= t.ones[0].as_ref().unwrap().hand.is_some_and(|h| h.way > 0.0 && h.far > 0.9);
            if (1.9..3.0).contains(&s) {
                let o = t.ones[0].as_ref().unwrap();
                assert!(o.place().x < 3.68 - 0.3, "{s}: it goes back by {}", o.place().x - 3.68);
            }
        });
        assert!(held && t.ones[0].as_ref().unwrap().sat.is_some_and(|s| s.1 < 0.0));
        assert!(t.ones[0].as_ref().unwrap().place().distance(vec2(3.68, 4.08)) < 0.03);
        assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), [1, 0]);
        said
    });
}

#[test]
fn a_cheek_that_our_fingers_have_let_go_stays_let_go() {
    // The page itself, and a program that only draws beside it: both hear from the server what our fingers have done, a little later.
    let stand = [[320, 408, 0, 2], [500, 400, 2, 2]];
    let mut page = films::pond(&stand, 0);
    let mut beside = films::pond(&stand, 0);
    page.shares(0, 1);
    beside.shares(1, 1);
    let feet = page.page(vec2(5.0, 4.0));
    let u = page.view.unit;
    let mut late: Told = Vec::new();
    for i in 1..120 {
        let t = i as f64 * 1000.0 / 60.0;
        let at = feet + vec2(-0.5 - 0.02 * i.min(30) as f32, -1.0) * u;
        match i {
            5 => assert!(matches!(page.pointer(1, at), Under::One(1, 1))),
            6..60 => drop(page.pointer(0, at)),
            60 => drop(page.pointer(2, at)),
            _ => {}
        }
        while let Some(m) = page.tells().filter(|m| m[0] != WALK) {
            let mut m: Vec<f64> = m.into_iter().map(|v| v as f64).collect();
            m.insert(2, 0.0);
            m.push(T + t);
            late.push((t + 80.0, m));
        }
        while late.first().is_some_and(|l| l.0 <= t) {
            let m = late.remove(0).1;
            page.hear(&m);
            beside.hear(&m);
        }
        page.tick(T + t, 1.0 / 60.0);
        beside.tick(T + t, 1.0 / 60.0);
        let held = |t: &Tang| t.ones[1].as_ref().unwrap().pulls[1].is_some();
        if i > 60 {
            assert!(!held(&page), "{i}: it has come back");
        }
        if i == 50 || i == 70 {
            assert_eq!(held(&beside), i == 50, "{i}");
        }
    }
}

#[test]
fn one_gets_the_corn_and_all_agree_who() {
    let stand: Vec<[i32; 4]> = (0..9).map(|k| [500 + (95.0 * (2.4 * k as f32).cos()) as i32 * 2, 400 + (45.0 * (2.4 * k as f32).sin()) as i32 * 2, 0, 2]).collect();
    for (n, seed, x) in [(1, 2, 500.0), (1, 3, 500.0), (2, 4, 500.0), (3, 7, 60.0), (5, 3, 500.0), (8, 6, 940.0), (8, 1, 500.0)] {
        let mut told: Told = vec![(200.0, vec![msg::CORN as f64, 1.0, 0.0, x, 400.0, seed as f64, T + 200.0])];
        for k in 0..n {
            let (a, at) = (2.4 * k as f64, 400.0 + 90.0 * k as f64);
            told.push((at, vec![GRAB as f64, 1.0, k as f64, T + at]));
            let from = [stand[k][0] as f64, stand[k][1] as f64];
            told.push((at, walk(k, from, [(x + a.cos() * 95.0).clamp(20.0, 980.0).round(), (400.0 + a.sin() * 45.0).round()], at)));
        }
        both(|pace| {
            let (mut said, mut long, mut has) = (Vec::new(), 0.0f32, None);
            let mut sulk = Vec::new();
            let t = plays_on(pace, &stand, &told, 7.0, |t, _| {
                talk(&mut said, t);
                if let Some((_, _, s)) = t.cob() {
                    long = long.max(s.ends[0].distance(s.ends[1]));
                }
                for k in 0..=BOX {
                    let Some(o) = t.ones[k].as_ref() else { continue };
                    match o.part {
                        Part::Eats(..) => assert_eq!(*has.get_or_insert(k), k),
                        Part::Sulks(..) if !sulk.contains(&k) => sulk.push(k),
                        Part::Tugs(..) => assert!((-0.4..10.4).contains(&o.place().x), "{k} is out of the pond: {}", o.place().x),
                        _ => {}
                    }
                }
            });
            let mut c = Corn::new(1, [0.0; 2], seed, 0.0);
            c.who = (0..n).collect();
            let who = c.wins().unwrap_or(BOX);
            assert_eq!((has, t.corn.is_none()), (Some(who), true));
            assert!(long > 1.5, "{n} of them have drawn it out to {long}");
            sulk.sort_unstable();
            // (Whoever has too far to go comes too late, for all alike.)
            let all = n + (n == 1) as usize - 1;
            assert!(sulk.len() == all || x != 500.0 && sulk.len() < all, "{sulk:?}");
            // Two of them say the same.
            let lost: Vec<_> = said.iter().filter(|s| *s == &(s.0, words::line("tang.lost", 1))).collect();
            assert_eq!(lost.len(), sulk.len().min(2), "{said:?}");
            (has, sulk, said.contains(&(who, words::line("tang.won", 1))))
        });
    }
}

#[test]
fn they_fall_from_whoever_has_caught_it_and_get_up_together() {
    for (n, trips) in [(1, 0), (2, 1), (3, 0), (5, 3), (8, 4), (20, 2), (20, 15)] {
        let stand: Vec<[i32; 4]> = (0..n.max(2)).map(|k| [120 + 40 * k, 460, 0, 2]).collect();
        let mut rope = vec![msg::ROPE as f64, 1.0, T + 500.0];
        rope.extend((0..n).map(|k| k as f64));
        let told: Told = vec![(100.0, rope), (9000.0, vec![TRIP as f64, 1.0, trips as f64, 5.0, T + 9000.0])];
        both(|pace| {
            let mut down: Vec<(usize, i32, bool)> = Vec::new();
            let mut last = 0.0;
            let t = plays_on(pace, &stand, &told, 13.0, |t, s| {
                let mut now: Vec<(f32, usize, i32, bool)> = Vec::new();
                for k in 0..=BOX {
                    let Some(Part::Fell(f)) = t.ones[k].as_ref().map(|o| o.part) else { continue };
                    last = s;
                    if f.t >= f.at && !down.iter().any(|d| d.0 == k) {
                        now.push((f.at, k, f.way as i32, f.swept));
                    }
                }
                now.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                down.extend(now.into_iter().map(|d| (d.1, d.2, d.3)));
            });
            // Whoever has caught it goes first, whoever has turned it last, and all are up in time.
            assert_eq!((down[0].0, down[0].1), (trips as usize, 0));
            assert_eq!(down.len(), n as usize + (n < 4) as usize);
            let turned = if n < 4 { 1 } else { 2 };
            assert!(down[down.len() - turned..].iter().all(|d| d.2) || trips < 2 && n > 3, "{down:?}");
            assert!((11.3..11.46).contains(&last), "{last}");
            assert!(t.rope.is_none() && t.ones.iter().flatten().all(|o| matches!(o.part, Part::None)));
            // To both sides of it.
            let x = |k: usize| if k == BOX { super::ROPE[2] } else { 1.2 + 0.4 * k as f32 };
            assert!(down[1..].iter().filter(|d| !d.2).all(|d| (x(d.0) > x(trips as usize)) == (d.1 > 0)));
            down
        });
    }
}

#[test]
fn when_nobody_else_is_there_the_neighbour_has_always_stood_there() {
    both(|pace| {
        let mut far = Vec::new();
        let mut said = Vec::new();
        let t = plays_on(pace, &[[380, 420, 3, 2]], &vec![], 48.0, |t, s| {
            talk(&mut said, t);
            if [16.0, 27.0, 38.0].iter().any(|w| (s - w).abs() < 1e-6) {
                far.push((t.ones[BOX].as_ref().unwrap().place().x * 100.0).round() as i32);
            }
        });
        assert!(far == [650, 575, 515], "{far:?}");
        assert!([0, BOX].iter().all(|k| matches!(t.ones[*k].as_ref().unwrap().part, Part::Rests(..))));
        assert!(said.len() == 1 && said[0].0 == 0, "{said:?}");
    });
    // People do something: they have not been leaning on each other.
    let mut t = plays_on(60.0, &[[380, 420, 3, 2]], &vec![], 48.0, |_, _| {});
    t.does(ACT, 2);
    t.tick(T + 48100.0, 0.016);
    assert!(t.ones.iter().flatten().all(|o| matches!(o.part, Part::None)));
}

// ---- all of them at once ----

#[test]
fn a_slow_computer_does_not_make_them_thin() {
    let stand = [[100, 400, 0, 2], [900, 200, 0, 0], [900, 700, 0, 2]];
    let told: Told = vec![(100.0, walk(0, [100.0, 400.0], [900.0, 420.0], 100.0)), (100.0, walk(1, [900.0, 200.0], [100.0, 220.0], 100.0)), (100.0, vec![ACT as f64, 2.0, 2.0, T + 100.0])];
    let wide = |pace: f64| {
        let mut least = [9.0f32; 3];
        let (mut rig, mut r, mut c) = (Rig::of(FINE), Raster::new(8, 8), Canvas::default());
        plays_on(pace, &stand, &told, 4.5, |t, _| {
            for (k, l) in least.iter_mut().enumerate() {
                t.ones[k].as_ref().unwrap().draw(&mut rig, &mut r, &mut c, 40.0);
                let on = (0..c.w).filter(|x| (0..c.h).any(|y| c.px[y * c.w + x][3] > 128)).count();
                *l = l.min(on as f32 / 40.0);
            }
        });
        least
    };
    let (fast, slow) = (wide(30.0), wide(2.7));
    assert!(fast.iter().zip(slow).all(|(f, s)| s > f * 0.85), "{fast:?} {slow:?}");
}

#[test]
fn a_full_pond_is_not_a_market() {
    let stand = films::crowd(20);
    let mut r = Rng::new(9);
    let mut told: Told = Vec::new();
    let mut at: Vec<[f64; 2]> = stand.iter().map(|s| [s[0] as f64, s[1] as f64]).collect();
    for i in 0..400 {
        let (t, k) = (300.0 + 100.0 * i as f64, r.below(20));
        let to = [r.range(60.0, 940.0).round() as f64, r.range(60.0, 780.0).round() as f64];
        told.push((t, walk(k, at[k], to, t)));
        at[k] = to;
        if i % 5 == 0 {
            told.push((t, vec![ACT as f64, r.below(20) as f64, r.below(8) as f64, T + t]));
        }
    }
    let mut began: Vec<Vec<f64>> = vec![Vec::new(); BOX + 1];
    let mut was = [0; BOX + 1];
    let mut t = films::pond(&stand, 0);
    let (mut next, mut loud) = (0, Vec::new());
    for i in 1..=2700 {
        let now = T + i as f64 * 1000.0 / 60.0;
        while next < told.len() && T + told[next].0 <= now {
            t.hear(&told[next].1);
            next += 1;
        }
        t.tick(now, 1.0 / 60.0);
        loud.extend(t.cues().iter().map(|c| now + c.delay as f64 * 1000.0));
        assert!((0..=BOX).filter(|k| !t.words(*k).is_empty()).count() <= 3);
        for k in 0..=BOX {
            let n = t.ones[k].as_ref().unwrap().said.2;
            if n != was[k] {
                was[k] = n;
                began[k].push(now);
            }
        }
    }
    assert!(began.iter().flatten().count() > 12);
    assert!(began.iter().all(|b| b.windows(2).all(|w| w[1] - w[0] >= 9000.0)), "somebody talks too much");
    loud.sort_by(f64::total_cmp);
    assert!(loud.len() > 60 && loud.windows(5).all(|w| w[4] - w[0] > 40.0), "too loud");
    // And in the end everybody has a place of its own.
    let all: Vec<Vec2> = t.ones.iter().flatten().map(|o| o.place()).collect();
    for i in 0..all.len() {
        for k in i + 1..all.len() {
            assert!(all[i].distance(all[k]) > 0.85, "{i} {k}: {}", all[i].distance(all[k]));
        }
    }
}

#[test]
fn every_act_is_over_when_it_says_so_and_is_no_other() {
    let stand: Vec<[i32; 4]> = (0..9).map(|k| [100 + 100 * k, 100 + 80 * (k % 3), 0, 2]).collect();
    let told: Told = (0..8).map(|k| (100.0, vec![ACT as f64, k as f64, k as f64, T + 100.0])).collect();
    let mut far = [0.0f32; 8];
    let t = plays_on(60.0, &stand, &told, 7.0, |t, _| {
        for (k, f) in far.iter_mut().enumerate() {
            let p = &t.ones[k].as_ref().unwrap().pose;
            *f = f.max((p.squash - 1.0).abs() + p.lean.abs().max_element() + p.yaw.abs() + p.pitch.abs() + p.head.abs().max_element());
        }
    });
    assert!(far.iter().all(|f| *f > 0.25), "{far:?}");
    assert!((0..8).all(|k| t.ones[k].as_ref().unwrap().idle(t.now)));
}

#[test]
fn there_is_enough_to_say() {
    for (what, all) in words::SAYS {
        assert_eq!(all.len(), if *what == "tang.say" { 16 } else { 8 }, "{what}");
    }
    // The numbers of these are on their way between all the programs that are out there: they stay what they were.
    assert_eq!((words::line("tang.say", 0), words::line("tang.say", 7), words::line("tang.comes", 0), words::line("tang.lost", 0)), ("谁请你们来的？", "都让让，我要发呆。", "走错了。来都来了。", "让你的。没站稳而已。"));
}
