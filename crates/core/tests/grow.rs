//! What it has become in the days they have spent together (grow/mod.rs): old friends find it as they left it, nothing of it is lost on
//! disk, and it grows by what they do, so much a day and no more.
use gaga_core::acts::together::find;
use gaga_core::grow::{Page, Stage};
use gaga_core::memory::Past;
use gaga_core::menu::id;
use gaga_core::mood::{today, Care};
use gaga_core::pet::{Pet, UNITS};
use gaga_core::util::Now;

const NOON: Now = Now { unix: 1.8e9, hour: 15, minute: 0, month: 1, day: 15, weekday: 5 };
/// A file as 1.10 has written it.
const OLD: &str = "gaga 1\nsize 1\nsound 1\nx 900\ny 600\nmood 70\nlast 1799999000\nborn 1799000000\nmeals 12\ntouched 345\nrope 37\n\
did.gym 9\nfar.gym 120\nlast.gym 1799990000\nstep.gym 7\non.gym 20832\ndid.read 5\nfar.read 9\nlast.read 1799990000\nstep.read 5\non.read 20832\n\
greeted 20833\nsouvenir 3\nsouvenir 1\nsouvenir 3\nknows 7\n";

fn pet(text: &str) -> Pet {
    let mut p = Pet::new(7, NOON);
    p.load(text);
    p.begin();
    p
}
fn go(p: &mut Pet, secs: f64) {
    let from = p.now;
    (1..=(secs * 30.0) as usize).for_each(|i| p.tick(1.0 / 30.0, from.later(i as f64 / 30.0 - p.skew)));
}

#[test]
fn it_is_as_old_as_they_know_it_and_forgets_nothing() {
    // An old friend: grown up, with what they have done together to its name.
    let mut p = pet(OLD);
    let g = p.memory.grow.clone();
    assert!(!g.young && g.stage() == Stage::Grown && g.id > 0 && p.size() == UNITS[1]);
    assert_eq!((g.days, g.peas(), g.own.clone(), g.set.clone(), g.out, g.owes), (7, 24, vec![0], vec![35, 33], true, true));
    assert_eq!((g.moments.len(), g.moments[0].kind, g.moments[0].day), (1, 1, 20821));
    // A new one on the same day looks the same to the last pixel, wherever people touch it. (That one knows nothing of all this.)
    let mut bare = pet(OLD);
    bare.memory.grow = Default::default();
    for i in 0..40 {
        if i == 20 {
            [&mut p, &mut bare].into_iter().for_each(|p| p.command(id::EAT));
        }
        go(&mut p, 0.2);
        go(&mut bare, 0.2);
        let shot = |p: &mut Pet| {
            let f = p.frame();
            (f.x, f.y, f.body.w, f.body.px.to_vec(), f.air.px.to_vec())
        };
        assert!(shot(&mut p) == shot(&mut bare), "picture {i}");
    }
    // Everything there is, read and written and read.
    let more = "grow.young 1\ngrow.up 7\ngrow.stage 1\nown 5\nset 5\nclass 5\nclass.day 20833\nail 2\nail.until 1800003600\npage 208171030007\nmoment 20817004081\nx.hill 7 K7Q2M\nx.reeds\n";
    p.load(&(p.save() + more));
    let (text, kept) = (p.save(), p.memory.grow.clone());
    assert!(kept.stage() == Stage::Lanky && kept.pages.contains(&Page { day: 20817, what: 103, n: 7 }) && kept.spare == ["x.hill 7 K7Q2M", "x.reeds"]);
    let mut q = Pet::new(8, p.now);
    q.load(&text);
    assert_eq!((&q.memory.grow, kept.id), (&kept, g.id));
    q.load(&q.save());
    assert_eq!(q.memory.grow, kept);

    // Everything there is to do in a day, twice: three steps, and no more than twelve peas. In the time machine: nothing.
    let mut q = pet("gaga 1\nborn 1799990000\ngrow 1\ngrow.young 1\nown 0\n");
    go(&mut q, 0.2);
    for round in 0..3 {
        let was = q.memory.grow.clone();
        if round == 2 {
            q.command(id::HOURS);
            go(&mut q, 0.2);
        }
        q.mood.care(Care::Pinch, q.now);
        q.memory.meals += 1;
        go(&mut q, 0.1);
        for name in ["gym", "read", "work", "bath", "sing", "cake", "hide"] {
            let day = today(q.now);
            let d: &mut Past = &mut q.memory.deeds[find(name).unwrap()];
            (d.times, d.day) = (d.times + 1, day);
            go(&mut q, 0.1);
        }
        let g = &q.memory.grow;
        if round == 2 {
            assert_eq!((g.up, g.made, g.did), (was.up, was.made, was.did));
        } else {
            assert_eq!((g.up, g.made, g.today, g.days, g.got, g.pages.len()), (3, 12, 12, 1, 7, 1));
        }
    }
    q.command(id::NOW);
    go(&mut q, 0.2);
    assert_eq!((q.memory.grow.up, q.memory.grow.made), (3, 12));
    // And on the next day again.
    let next = NOON.later(86_400.0);
    q.tick(0.1, next);
    q.mood.care(Care::Pinch, next);
    q.tick(0.1, next.later(0.1));
    let g = &q.memory.grow;
    assert_eq!((g.up, g.made, g.today, g.days, g.got), (4, 13, 1, 2, 1));
}

/// Grown, there is nothing left of all that: with or without a drawer it is the same duck. And whatever happens while it changes, it has.
#[test]
fn it_grows_up_and_stays_so() {
    let young = |up: u32, stage: u8| pet(&format!("gaga 1\nborn 1799990000\ngrow 1\ngrow.young 1\ngrow.up {up}\ngrow.stage {stage}\nown 0\n"));
    for (up, stage, to) in [(6, 0, Stage::Lanky), (21, 1, Stage::Grown)] {
        for cut in [false, true] {
            let mut p = young(up, stage);
            let small = p.size();
            p.play(gaga_core::acts::by_name("molt", "").unwrap(), 0.3);
            go(&mut p, 1.0);
            if cut {
                p.command(id::EAT);
            }
            go(&mut p, 8.0);
            p.frame();
            let g = &p.memory.grow;
            assert!(g.stage() == to && g.young == (to < Stage::Grown) && p.size() > small, "{up} {cut}");
            assert!(g.has(12) && g.pages.iter().any(|q| q.what == 80) && g.moments.iter().any(|q| q.kind == stage as u16 + 2));
        }
    }
    // The time machine: small, half grown, and back to what it is.
    let mut p = pet(OLD);
    let was = p.memory.grow.clone();
    for (line, to) in [(id::SMALL, Stage::Fluff), (id::HALF, Stage::Lanky), (id::SMALL, Stage::Fluff), (id::NOW, Stage::Grown)] {
        p.command(line);
        go(&mut p, 6.0);
        p.frame();
        assert_eq!(p.memory.grow.stage(), to);
    }
    assert!(p.memory.grow == was && p.size() == UNITS[1]);
}
