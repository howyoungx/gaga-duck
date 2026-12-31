//! What others are told about cards and slips (docs/town/, tools/town/check.py) is what the core does; and every name that the two wheels
//! can make is one that it may be called by.
mod common;
use common::*;
use gaga_core::acts::guests;
use gaga_core::glam::{vec2, Vec2};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Pet, Pointer};
use gaga_core::town::card::{self, Paper};
use gaga_core::town::{words::*, Visitor, PAGE};
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `WRITE=1 cargo test -p gaga-core --test town_format` writes it anew.
#[test]
fn the_list_of_words_is_the_one_in_the_program() {
    let list = |name: &str, all: &[&str]| {
        let rows: Vec<String> = all.chunks(8).map(|r| format!("    {}", r.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(", "))).collect();
        format!("  \"{name}\": [\n{}\n  ]", rows.join(",\n"))
    };
    let all = [
        format!("  \"v\": 1,\n  \"page\": \"{PAGE}\",\n  \"letters\": \"23456789abcdefghjkmnpqrstuvwxyz\",\n  \"far\": \"{FAR}\""),
        list("species", &SPECIES[1..]), list("wear", &WEARS), list("stage", &STAGES), list("temper", &TEMPERS), list("can", CAN), list("did", DID), list("gift", &GIFTS),
        list("first", FIRST), list("second", SECOND), list("say", SLIPS),
    ];
    let (text, file) = (format!("{{\n{}\n}}\n", all.join(",\n")), root().join("docs/town/words.json"));
    if std::env::var("WRITE").is_ok() {
        std::fs::write(&file, &text).unwrap();
    }
    assert!(std::fs::read_to_string(&file).unwrap().replace('\r', "") == text, "docs/town/words.json is not the list of today: WRITE=1");
}

#[test]
fn every_name_is_a_good_one() {
    assert_eq!((FIRST.len(), SECOND.len(), SLIPS.len()), (48, 48, 12));
    // As in lines.rs.
    const NEVER: &[&str] = &["主人", "宝宝", "胖", "瘦", "丑", "死", "病", "黄", "鸭头", "鸭脖", "烤鸭", "点鸭", "叫鸭", "做鸭", "冲鸭", "咕", "噶", "面包", "石子", "圆石", "嘎了"];
    for (i, a) in FIRST.iter().enumerate() {
        assert!((2..=5).contains(&a.chars().count()) && a.ends_with('的') && !FIRST[..i].contains(a), "{a}");
        for (k, b) in SECOND.iter().enumerate() {
            let n = name([i as u16, k as u16]);
            assert!((1..=3).contains(&b.chars().count()) && !SECOND[..k].contains(b) && !NEVER.iter().any(|w| n.contains(w)), "{n}");
        }
    }
    assert!(SLIPS.iter().all(|s| s.chars().count() <= 16 && s.ends_with('。') && !NEVER.iter().any(|w| s.contains(w))));
    assert_eq!([name([48, 0]), name([0, 9999])], [FAR, FAR]);
}

/// The good ones are let in, the bad ones are not, and the tool says so, too; and by the same link.
#[test]
fn the_tool_and_the_core_agree() {
    let (dir, tool) = (root().join("docs/town/examples"), root().join("tools/town/check.py"));
    let python = |args: &[&str]| Command::new("python3").env("PYTHONIOENCODING", "utf-8").env("PYTHONDONTWRITEBYTECODE", "1").arg("-I").arg(&tool).args(args).output().ok();
    let there = python(&["--help"]).is_some();
    let mut seen = [0; 2];
    for (bad, dir) in [(false, dir.clone()), (true, dir.join("bad"))] {
        for file in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
            let (text, what) = (std::fs::read_to_string(&file).unwrap(), file.display().to_string());
            let read = card::read(&text);
            assert_eq!(read.is_none(), bad, "{what}");
            seen[bad as usize] += 1;
            if !there {
                continue;
            }
            let says = python(&[&what]).unwrap();
            let words = String::from_utf8_lossy(&says.stdout).into_owned();
            assert_eq!(says.status.success(), !bad, "{what}: {words}");
            let Some(p) = read else { continue };
            let n = match p { Paper::Card(c) => c.name, Paper::Slip(s) => s.name };
            assert!(words.contains(&name(n)), "{what}: {words}");
            let link = String::from_utf8(python(&["--link", &what]).unwrap().stdout).unwrap();
            assert_eq!(card::unfold(&link), Some(p), "{link}");
            let back = String::from_utf8(python(&["--open", &card::link(&p)]).unwrap().stdout).unwrap();
            assert_eq!(card::read(back.trim()), Some(p), "{back}");
        }
    }
    assert_eq!(seen, [4, 10]);
    // And a few that are not worth a file.
    let good = std::fs::read_to_string(dir.join("duck.json")).unwrap();
    for (from, to) in [
        ("\"v\":1", "\"v\":1.0"), ("\"v\":1", "\"v\":true"), ("\"v\":1", "\"v\":\"1\""), ("duck", "Duck"), ("duck", "axolotl"), ("[0,0]", "[-1,0]"), ("[0,0]", "[1e1,0]"), ("[0,0]", "[true,0]"), ("[0,0]", "[0,10000]"),
        ("[0,0]", "[01,0]"), ("\"scarf\"", "null"), ("{\"wear\":\"scarf\",\"stage\":\"grown\"}", "[]"), ("\"sign\"", "\"sign\",\"a\",\"b\""), ("\"sign\"", "\"sign\",\"a\",\"b\",\"c\""), ("p3x8", "p3x"), ("\"kind\"", "\"\\u006bind\""),
        ("\"v\":1", "\"v\":1,\"x\":NaN"), ("\"v\":1", "\"v\":1,\"x\":[0,1,2,3,4,5,6,7,8,9]"), ("\"v\":1", "\"v\":1,\"x\":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14]"), ("\"v\":1", "\"v\":1,\"x\":\"\\ud800\""), ("\"v\":1", "\"v\":1,\"x\":1e999"),
        ("\"v\":1", "\u{a0}\"v\":1"), ("duck", "鸭"),
    ] {
        let text = good.replacen(from, to, 1);
        assert_ne!(text, good, "{from}");
        if there {
            let file = std::env::temp_dir().join(format!("gaga-town-{}.json", std::process::id()));
            std::fs::write(&file, &text).unwrap();
            let says = python(&[file.to_str().unwrap()]).unwrap();
            let _ = std::fs::remove_file(&file);
            assert_eq!(says.status.success(), card::read(&text).is_some(), "{text}: {}", String::from_utf8_lossy(&says.stdout));
        }
    }
}

/// A press at this place of the stage.
fn tap(l: &mut Life, at: Vec2) {
    let px = l.p.spot + vec2(at.x, -at.y) * l.p.unit();
    l.p.pointer(Pointer::Down(px));
    l.quick(0.05, 0.02);
    l.p.pointer(Pointer::Up(px));
    l.quick(0.05, 0.02);
}

/// Two turns of the wheels, the hammer: that is its name, and it still is after a restart. On a telephone, too.
#[test]
fn people_give_it_a_name() {
    for area in [DESK, Area { x: 0.0, y: 0.0, w: 390.0, h: 700.0, scale: 1.0 }] {
        let mut l = Life::new(monday());
        l.p.areas = vec![area];
        l.p.spot = vec2(area.w * 0.5, area.h - 120.0);
        l.p.home = l.p.spot;
        l.p.command(id::PLATE);
        l.quick(4.0, 1.0 / 60.0);
        assert_eq!(l.p.doing(), "plate");
        assert_eq!(l.p.memory.town.door, 0);
        // A finger's breadth above the plate, and below it: 24 pixels from the middle of each half.
        for at in [vec2(-0.6, 0.85), vec2(-0.6, 0.12), vec2(-0.6, 0.6)] {
            tap(&mut l, at);
            l.quick(0.5, 1.0 / 60.0);
        }
        let heard: Vec<_> = l.said.iter().map(|s| s.1.clone()).collect();
        tap(&mut l, vec2(0.36, 0.12));
        let t = l.p.memory.town.clone();
        assert!(t.hung(), "{area:?}");
        assert!(heard.iter().any(|s| s.starts_with(&name(t.name))), "{heard:?} but it is {}", name(t.name));
        assert!(l.asked.contains(&Ask::Save));
        l.quick(12.0, 1.0 / 60.0);
        assert_ne!(l.p.doing(), "plate");
        l.restart(60.0);
        assert_eq!(l.p.memory.town, t);
        // Turned over: nobody is at home; and back again. It is the same door.
        for open in [false, true] {
            l.p.command(id::PLATE);
            l.quick(9.0, 1.0 / 60.0);
            assert_eq!(l.p.memory.town, gaga_core::town::Town { open, ..t.clone() });
        }
        // Another name is another door.
        l.p.command(id::NAME);
        l.quick(4.0, 1.0 / 60.0);
        tap(&mut l, vec2(0.36, 0.12));
        assert!(l.p.memory.town.hung() && l.p.memory.town.door != t.door && l.p.memory.town.name == t.name);
        let _ = Pet::save(&l.p);
    }
}

/// Nobody touches it: it turns one itself, and nails it up. And the small cross ends it: then it has none.
#[test]
fn left_alone_it_names_itself_and_the_cross_ends_it() {
    let mut l = Life::new(monday());
    l.p.world.quiet = 60.0;
    l.p.command(id::PLATE);
    l.quick(27.0, 1.0 / 60.0);
    assert!(l.p.memory.town.hung() && l.p.doing() != "plate");
    for wish in [id::PLATE, id::GUESTS] {
        let mut l = Life::new(monday());
        if wish == id::GUESTS {
            l.p.memory.town.names([0, 0], &mut gaga_core::util::Rng::new(3));
        }
        l.p.command(wish);
        l.quick(4.5, 1.0 / 60.0);
        let at = (l.p.cross().expect("a cross") - l.p.spot) / l.p.unit() * vec2(1.0, -1.0);
        tap(&mut l, at);
        l.quick(2.5, 1.0 / 60.0);
        assert!(!["plate", "guests"].contains(&l.p.doing()), "{}", l.p.doing());
        assert_eq!(l.p.memory.town.door > 0, wish == id::GUESTS);
    }
}

/// Numbers that nobody knows are said to be that; and a full book is turned from the first page to the last.
#[test]
fn its_book_of_guests_reads_anything() {
    let odd = Visitor { day: 1, species: 255, name: [9999; 2], wear: 255, stage: 2, temper: 255, gift: 255, door: 0 };
    assert_eq!(guests::about(&odd), "戴的认不得，留的认不得");
    assert_eq!(guests::about(&Visitor { wear: 0, gift: 0, ..odd }), "空手来");
    assert_eq!(guests::about(&Visitor { wear: 2, gift: 8, ..odd }), "戴围巾，留一只袜子");
    assert!(!guests::note(&odd).is_empty());
    let mut l = Life::new(monday());
    l.p.memory.town.names([0, 0], &mut gaga_core::util::Rng::new(3));
    for door in 1..=20 {
        l.p.memory.town.notes(Visitor { door, ..odd });
    }
    let kept = l.p.memory.town.clone();
    l.p.command(id::GUESTS);
    for _ in 0..24 {
        l.quick(1.0, 1.0 / 60.0);
        l.p.frame();
        tap(&mut l, vec2(-3.0, 0.8));
        tap(&mut l, vec2(-1.3, 0.8));
    }
    assert_eq!(l.p.doing(), "guests");
    assert_eq!(l.p.memory.town, kept);
}
