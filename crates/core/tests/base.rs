//! What the town and the days after it is grown stand on: old files and older versions lose nothing, whatever
//! comes from outside does no harm, and a second duck leaves no trace on the first.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::grow::Stage;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Ask, Pet};
use gaga_core::town::card::{self, Card, Paper, Slip};
use gaga_core::town::json::{self, Json, Limits};
use gaga_core::town::{Mail, Visitor, GUESTS, PAGE};
use gaga_core::util::Rng;

fn friend() -> Card {
    Card { species: 1, name: [12, 40], wear: 2, stage: Stage::Grown, temper: 1, can: 0b111111, door: 123_456_789, visit: 4321 }
}
fn slip() -> Slip {
    Slip { to: 123_456_789, visit: 4321, species: 1, name: [5, 9], did: [1, 3, 0, 0], gift: 2, say: 7 }
}
/// All that is new, and some more that only a later one knows.
fn full(p: &mut Pet) {
    let g = &mut p.memory.grow;
    (g.temper, g.told, g.late) = ((3, 20_800), [20_801, 1, 2, 3, 4, 5, 6, 7, 8], [2026, 20_700, 20_600]);
    g.spare = vec!["x.town2 4 5 6".into(), "x.hill 7 reeds".into()];
    let t = &mut p.memory.town;
    t.names([3, 9999], &mut Rng::new(1));
    (t.day, t.sent, t.shut) = (20_799, (1..=8).map(|k| 923_521 - k).collect(), (1..=16).map(|k| 887_503_681 - k).collect());
    for k in 0..25u32 {
        t.notes(Visitor { day: 20_000 + k, species: 255, name: [9999; 2], wear: 255, stage: 2, temper: 255, gift: 255, door: 887_503_681 - k });
    }
}

#[test]
fn what_is_new_comes_back_and_an_older_version_loses_nothing_of_it() {
    let mut a = Pet::new(1, monday());
    a.memory.born = 1.79e9;
    full(&mut a);
    a.settings.claw = true;
    let text = a.save();
    assert!(text.lines().all(|l| l.len() <= 200), "{text}");
    assert_eq!(a.memory.town.guests.len(), GUESTS);
    let mut b = Pet::new(2, monday());
    b.load(&text);
    assert_eq!((&b.memory, b.settings.claw), (&a.memory, true));
    // 1.13 knows none of these lines: it keeps all that begin with "x." as they are, the first 64 of them, and writes them at the end.
    let (x, own): (Vec<_>, Vec<_>) = text.lines().partition(|l| l.starts_with("x."));
    assert!(x.len() <= 64);
    let old = own.into_iter().filter(|l| !l.starts_with("claw")).chain(x).map(|l| format!("{l}\n")).collect::<String>();
    b.load(&old);
    assert_eq!((&b.memory, b.settings.claw), (&a.memory, false));
    // And one from before there was any of this has none.
    let old = text.lines().filter(|l| !l.starts_with("x.") && !l.starts_with("claw")).map(|l| format!("{l}\n")).collect::<String>();
    b.load(&old);
    assert!(b.memory.town == Default::default() && b.memory.grow.temper == (0, 0) && b.memory.grow.id == a.memory.grow.id && b.memory.born == 1.79e9);
    assert!(!b.save().contains("x."));
}

#[test]
fn one_wrong_number_costs_one_line_only() {
    let mut p = Pet::new(1, monday());
    full(&mut p);
    let text = p.save();
    for (from, to) in [
        ("x.temper 3 ", "x.temper 7 "), ("x.temper 3 ", "x.temper +3 "), ("x.temper 3 ", "x.temper  3 "), ("x.old 20801 1", "x.old 20801"), ("x.late 2026", "x.late 2026.0"),
        ("x.late 2026", "x.late 99999999999"), ("x.town 3 9999 1", "x.town 3 10000 1"), ("x.town 3 9999 1", "x.town 3 9999 2"), ("x.sent 9", "x.sent 0 9"), ("x.shut 8", "x.shut 1 8"),
        ("x.guest 20024 255", "x.guest 20024 256"), ("x.guest 20024 255", "x.guest 20024 -1"),
    ] {
        let broken = text.replacen(from, to, 1);
        assert_ne!(broken, text, "{from}");
        let mut q = Pet::new(2, monday());
        q.load(&broken);
        // The line is gone, and all the others are there.
        let line = text.lines().find(|l| l.starts_with(from)).unwrap();
        assert_eq!(q.save().lines().filter(|l| l.starts_with("x.")).collect::<Vec<_>>(), text.lines().filter(|l| l.starts_with("x.") && *l != line).collect::<Vec<_>>(), "{to}");
    }
}

#[test]
fn a_paper_that_was_written_is_read() {
    for p in [Paper::Card(friend()), Paper::Slip(slip()), Paper::Card(Card { species: 0, name: [0, 9999], wear: 0, stage: Stage::Fluff, temper: 0, can: 0, door: 1, visit: 0 })] {
        let text = card::write(&p);
        assert!(text.len() <= 512 && !text.contains(char::is_whitespace), "{text}");
        assert_eq!(card::read(&text), Some(p), "{text}");
        let link = card::link(&p);
        assert!(link.len() < 400 && link.starts_with(PAGE), "{link}");
        for l in [&link[..], link.split_once('#').unwrap().1, &format!("  {link}\n")] {
            assert_eq!(card::unfold(l), Some(p));
        }
    }
    for (n, long) in [(1, 6), (887_503_681, 6), (923_521, 4), (77, 4)] {
        assert_eq!(card::number(&card::letters(n, long), long), Some(n));
    }
    // As they stand in docs/architecture.md, with something new in them.
    let ours = r#"{"v":1,"kind":"card","species":"duck","name":[12,40],"look":{"wear":"scarf","stage":"grown","shoes":2},"temper":"bookish", "can":["wave","sit","peck","fly","gift"],"door":"k7m2q9","visit":"p3x8","mood":[1]}"#;
    let Some(Paper::Card(c)) = card::read(ours) else { panic!("a good one is not read") };
    assert_eq!((c.species, c.name, c.wear, c.temper, c.can), (1, [12, 40], 2, 1, 0b1111));
    // Whoever we do not know, and wears what we do not know, comes in all the same.
    let Some(Paper::Card(c)) = card::read(&ours.replace("duck", "axolotl").replace("scarf", "cape")) else { panic!("a stranger is not let in") };
    assert_eq!((c.species, c.wear), (0, 0));
    for (from, to) in [
        ("\"v\":1", "\"v\":2"), ("\"v\":1", "\"v\":\"1\""), ("\"kind\":\"card\"", "\"kind\":\"slip\""), ("\"species\":\"duck\",", ""), ("duck", "Duck"), ("duck", ""), ("duck", "http://a.b"),
        ("duck", "a_very_long_word_x"), ("[12,40]", "[12]"), ("[12,40]", "[12,10000]"), ("[12,40]", "[-1,40]"), ("[12,40]", "[1.5,40]"), ("[12,40]", "\"GAGA\""), ("k7m2q9", "k7m2q"), ("k7m2q9", "k7m2q0"),
        ("p3x8", "P3X8"), ("\"v\":1", "\"v\":1,\"v\":1"), ("scarf", "<b>"), ("\"temper\":\"bookish\"", "\"temper\":null"), ("[\"wave\"", "[1"), ("[1]", "[1],"), ("[1]", "[[[1]]]"), ("[1]}", "[1]}}"),
        ("[\"wave\"", "[\"a\",\"b\",\"c\",\"d\",\"wave\""),
    ] {
        let bad = ours.replacen(from, to, 1);
        assert!(bad != ours && card::read(&bad).is_none(), "{bad}");
    }
    assert!(card::read(&ours.replace("shoes", &"s".repeat(400))).is_none(), "one that is too long is read");
}

#[test]
fn json_is_read_strictly() {
    let l = Limits { bytes: 100, deep: 3, items: 9 };
    assert_eq!(json::read(r#" {"a" : [1, -2.5e1, true, null], "b":"\u5B57\ud83d\ude00\n"} "#, l), Some(Json::Map(vec![
        ("a".into(), Json::List(vec![Json::Num(1.0), Json::Num(-25.0), Json::Bool(true), Json::Null])), ("b".into(), Json::Text("字😀\n".into())),
    ])));
    assert_eq!(json::read("[[[]]]", l), Some(Json::List(vec![Json::List(vec![Json::List(vec![])])])));
    for bad in [
        "", " ", "[", "]", "{", "[1,]", "[,1]", "[1 2]", "{\"a\"}", "{\"a\":1,}", "{a:1}", "{\"a\":1,\"a\":2}", "[1}", "NaN", "Infinity", "1e999", "01", "1.", ".5", "+1", "-", "1 1", "'a'", "\"a", "\"\\x\"", "\"\\u12\"",
        "\"\\ud800\"", "\"\t\"", "tru", "[[[[]]]]", "[1,2,3,4,5,6,7,8,9]", "\u{feff}1", "1\0",
    ] {
        assert_eq!(json::read(bad, l), None, "{bad:?}");
    }
    assert_eq!(json::read(&json::quote("a\"\\\n\u{1}字"), l), Some(Json::Text("a\"\\\n\u{1}字".into())));
}

/// Somebody has changed them, cut them off, pasted them twice. Nothing breaks, nobody comes in, and nothing on disk is another thing.
#[test]
fn whatever_comes_from_outside_does_no_harm() {
    let mut r = Rng::new(5);
    let mut p = Pet::new(1, monday());
    p.memory.born = 1.79e9;
    p.begin();
    let (kept, doing) = (p.save(), p.doing());
    let good = [Paper::Card(friend()), Paper::Slip(slip())];
    let mut read = 0;
    for i in 0..1000 {
        let paper = &good[i % 2];
        let link = i % 4 > 1;
        let mut text = if link { card::link(paper) } else { card::write(paper) }.into_bytes();
        for _ in 0..1 + r.below(3) {
            let at = r.below(text.len().max(1)).min(text.len().saturating_sub(1));
            match r.below(5) {
                0 => text.truncate(at),
                1 => text.insert(at, r.next() as u8),
                2 if !text.is_empty() => text[at] = b"{}[]\",:#0a\0\xff"[r.below(12)],
                3 => text.extend(text.clone()),
                _ => text.make_ascii_uppercase(),
            }
        }
        let text = String::from_utf8_lossy(&text);
        let of = if link { card::unfold(&text) } else { card::read(&text) };
        // (A letter in the middle of a word may make another word of it: then that is a good one.)
        if let Some(o) = of {
            read += 1;
            assert_eq!(card::read(&card::write(&o)), Some(o), "{text}");
        } else {
            assert_eq!(p.mail(&text), Mail::Shut);
        }
    }
    assert!(read < 200, "{read} of a thousand were let in");
    for text in ["", "#", "v1.", "#v1.", "#v1.====", "#v2.e30", "#how", "https://a.b/#v1.e30", &"v1.".repeat(900), "嘎"] {
        assert_eq!(p.mail(text), Mail::Shut, "{text}");
    }
    assert_eq!((p.save(), p.doing(), p.who(), p.visited()), (kept, doing, String::new(), 0));
}

/// What is not ready is not to be seen, whatever stands in the file; and a line that somebody chooses all the same does nothing.
#[test]
fn what_is_not_ready_is_not_there() {
    let mut l = Life::new(monday());
    full(&mut l.p);
    l.p.memory.grow.gain(16);
    l.p.memory.grow.gain(24);
    l.p.can_claw = true;
    fn all(items: Vec<Item>, to: &mut Vec<(u32, String)>) {
        items.into_iter().for_each(|i| match i {
            Item::Do { id, text, .. } => to.push((id, text)),
            Item::Sub { text, items } => {
                to.push((0, text));
                all(items, to);
            }
            Item::Line => {}
        });
    }
    let mut lines = vec![];
    all(l.p.menu(), &mut lines);
    l.p.menu_closed();
    let town = |id: u32| match id {
        id::AHEAD => gaga_core::grow::later::READY,
        id::CLAW => gaga_core::town::claw::READY,
        _ => gaga_core::town::ready(id),
    };
    for (id, text) in &lines {
        assert!(text.chars().count() <= 14, "{text}");
        assert!(!(*id == id::AHEAD || (id::TOWN..600).contains(id)) || town(*id), "{id} {text} is in the menu");
    }
    assert!(gaga_core::town::READY || acts::post::READY || acts::visit::READY || lines.iter().all(|q| !q.1.contains("芦苇塘（")), "{lines:?}");
    let kept = l.p.save();
    for id in (id::TOWN..600).chain([id::AHEAD]).filter(|id| !town(*id)) {
        l.p.command(id);
        l.quick(0.3, 0.1);
        assert!(!l.p.asks().iter().any(|a| *a == Ask::Link), "{id}");
    }
    l.p.memory.today = 0;
    let what = |s: &str| s.lines().filter(|l| l.starts_with("x.") || l.starts_with("own") || l.starts_with("claw")).map(String::from).collect::<Vec<_>>();
    assert_eq!(what(&l.p.save()), what(&kept));
}

/// Both of them are in the picture; and when the other one has gone it is as if nobody had been there.
#[test]
fn a_guest_is_seen_and_leaves_no_trace() {
    let mut l = Life::new(monday());
    l.p.world.quiet = 60.0;
    let shot = |p: &mut Pet| {
        let f = p.frame();
        (f.x, f.y, f.body.w, f.body.px.to_vec(), f.air.px.to_vec())
    };
    // So many pixels of the body there are on each side of the middle between the two.
    let sides = |p: &mut Pet| {
        let (x, u) = (p.spot.x, p.unit());
        let f = p.frame();
        let mid = (x + 0.95 * u - f.x as f32) as usize;
        let n = |from: usize, to: usize| (0..f.body.h).flat_map(|y| (from..to.min(f.body.w)).map(move |x| (x, y))).filter(|(x, y)| f.body.px[y * f.body.w + x][3] > 200).count();
        [n(0, mid), n(mid, f.body.w)]
    };
    let alone = sides(&mut l.p);
    l.p.play(acts::by_name("visit", "back").unwrap(), 0.0);
    // (It has come in, and stands there.)
    l.quick(8.5, 1.0 / 30.0);
    assert!(l.p.guest.is_some());
    let both = sides(&mut l.p);
    assert!(alone[0] > 10_000 && both[0] > 10_000 && both[1] > 10_000 && alone[1] < 500, "{alone:?} {both:?}");
    // It is cut short: it is gone in a moment.
    l.p.play(acts::by_name("idle", "").unwrap(), 0.2);
    l.quick(0.4, 1.0 / 30.0);
    assert!(l.p.guest.is_none());
    for i in 0..30 {
        l.quick(1.0 / 30.0, 1.0 / 30.0);
        let now = shot(&mut l.p);
        l.p.redraw();
        let new = shot(&mut l.p);
        // (From one picture to the next it keeps what has moved by less than a fifth of a pixel: that is up to 470 where nobody ever was. The first one is drawn from scratch.)
        let far = now.3.iter().zip(&new.3).chain(now.4.iter().zip(&new.4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 30)).count();
        assert!((now.0, now.1, now.2) == (new.0, new.1, new.2) && far <= if i == 0 { 0 } else { 600 }, "picture {i} after that: {far}");
    }
}
