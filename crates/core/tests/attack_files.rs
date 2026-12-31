//! The file it remembers everything in, after all that can happen to a file: cut off, scribbled on, from another version,
//! from a computer whose clock was wrong. Whatever stands in it, the duck lives, and what it writes next is clean.
mod common;
use common::*;
use gaga_core::acts::together::find;
use gaga_core::grow::{Grow, Moment, Page};
use gaga_core::memory::{Memory, Past, Sulks};
use gaga_core::pet::Settings;
use gaga_core::pond::Trip;
use gaga_core::town::{Town, Visitor};
use gaga_core::util::Rng;

/// One line for every single thing it remembers. It is out at the pond (the lines that begin with "trip").
const KEPT: &str = "gaga 1\nsize 2\nsound 1\nvolume 0.4\nbed 1380\nwake 480\nroam 0\ntalk 1\nautostart 1\nclingy 2\nsass 2\nx 1200\ny 900\nmood 41.5\n\
last 1800233990\nday 20836\nkind 1\ncold 1\nseen 1.5\nsince 0.75\nblue 77\nsnub 1\nmend 5\nmoody 1800240000\nwilted 1\nmeal 1800220000\nmeal 1800230000\n\
game 1800231000\nborn 1799000000\nmeals 12\ntouched 345\nrope 37\ncatch 42\njumps 678\n\
did.gym 3\nfar.gym 120\nlast.gym 1800200000\nstep.gym 3\non.gym 20835\ndid.read 2\nfar.read 9\nlast.read 1800210000\nstep.read 2\non.read 20836\nmark.gym 1800236000\nmark.belly 1800236400\ntale.read 20836\nrare 4\n\
balk.asked 9\nbalk.last 1800220000\nbalk.day 20836\nbalk.times 3\nbalk.waits 5\nbalk.balked 1\nbalk.told 1800221000\nbalk.cut 1\nbalk.meek 1800400000\nleave.bath 1800150000\nleave.gym 1800160000\nlag 33.5\nrecord 20836\ntrips 4\nhome 1800100000\n\
trip 1800233000\ntrip.until 1800236000\ntrip.total 3600\ntrip.calls 2\ntrip.missed 1\ntrip.called 1800233500\ntrip.letters 2\ntrip.letter 3\n\
trip.answer 1800234100\ntrip.snack 1\ntrip.lamp 1\ntrip.marks 9\ngreeted 20836\nhellos 7\ntorn 20819\nsouvenir 3\nsouvenir 1\ngift 6\nknows 5\nquiet 1800237600\nedge 1\ntoday 20836\npinches 17\nfound 20833\nwear 2\n\
grow 1\ngrow.id 812345678901234\ngrow.young 1\ngrow.up 7\ngrow.stage 1\ngrow.day 20836\ngrow.got 5\ngrow.did 3\ngrow.days 12\ngrow.owes 1\npea.made 88\npea.spent 40\npea.today 9\n\
own 0\nown 5\nset 5\nset 35\nnest 1\nclass 5\nclass.day 20836\nail 1\nail.until 1800240000\nail.day 20836\npage 208351030007\npage 208360010017\nmoment 20824001002\nmoment 20835004081\n\
claw 1\nx.temper 1 20830\nx.old 20834 20801 20802 20803 0 0 0 0 0\nx.late 2026 20831 20820\nx.came 20832 6\nx.town 3 1 1 99 20829\nx.sent 5 6\nx.shut 7\nx.guest 20830 2 0 1 3 2 4 5 8\nx.hill 7 reeds\n";

const NONSENSE: [&str; 27] = [
    "NaN", "-nan", "inf", "-inf", "1e400", "-1e400", "-1", "-0", "-1e300", "1e300", "1e39", "-1e39", "4294967296", "1800239999999", "1e-320", "0",
    "", " ", "abc", "0x1F", "１２", "1,5", "--5", "7 8", "\u{0}", "💛", "99999",
];

fn at_home() -> String {
    KEPT.lines().filter(|l| !l.starts_with("trip.") && !l.starts_with("trip ")).map(|l| format!("{l}\n")).collect()
}

/// Reads this, lives on for two minutes, writes; and what it wrote it reads as it is.
fn survives(l: &mut Life, text: &str, secs: f64, what: &str) {
    l.again(monday(), Some(text));
    l.quick(secs, 1.0);
    sane(l, what);
    let wrote = l.p.save();
    l.p.load(&wrote);
    assert_eq!(l.p.save(), wrote, "{what}: read and written again it is something else");
}

/// Nonsense in every line, one after the other.
fn scribble(text: &str, part: usize) {
    let mut l = Life::new(monday());
    for (i, line) in text.lines().enumerate().skip(1).filter(|(i, _)| i % 3 == part) {
        let key = line.split(' ').next().unwrap();
        for bad in NONSENSE {
            let t: String = text.lines().enumerate().map(|(j, l)| if i == j { format!("{key} {bad}\n") } else { format!("{l}\n") }).collect();
            survives(&mut l, &t, 120.0, &format!("{key} {bad:?}"));
        }
    }
}
#[test]
fn nonsense_in_any_line_does_no_harm_1() {
    scribble(&at_home(), 0);
}
#[test]
fn nonsense_in_any_line_does_no_harm_2() {
    scribble(&at_home(), 1);
}
#[test]
fn nonsense_in_any_line_does_no_harm_3() {
    scribble(&at_home(), 2);
}
#[test]
fn nonsense_in_any_line_does_no_harm_at_the_pond_1() {
    scribble(KEPT, 0);
}
#[test]
fn nonsense_in_any_line_does_no_harm_at_the_pond_2() {
    scribble(KEPT, 1);
}
#[test]
fn nonsense_in_any_line_does_no_harm_at_the_pond_3() {
    scribble(KEPT, 2);
}

/// The disk was full, the power went: the file ends anywhere.
#[test]
fn half_a_file_does_no_harm() {
    let mut l = Life::new(monday());
    for end in (0..=KEPT.len()).step_by(3) {
        survives(&mut l, &KEPT[..end], 5.0, &format!("cut off after {:?}", &KEPT[end.saturating_sub(20)..end]));
    }
}

/// Lines twice, in any order, glued together, with the ends of lines of other systems.
#[test]
fn a_shuffled_file_does_no_harm() {
    let mut l = Life::new(monday());
    let mut r = Rng::new(3);
    let lines: Vec<&str> = KEPT.lines().collect();
    for i in 0..250 {
        let n = r.below(120);
        let mut t = String::new();
        for _ in 0..n {
            t += r.pick(&lines);
            t += r.pick(&["\n", "\n", "\n", "\r\n", "\n\n", " ", "", "\r", "\t\n"]);
        }
        survives(&mut l, &t, 20.0, &format!("shuffled {i}: {t:?}"));
    }
    survives(&mut l, &"souvenir 1\nmeal 1800000000\ngame 1800000000\n".repeat(20_000), 5.0, "a very long one");
    survives(&mut l, &format!("\u{feff}{KEPT}"), 5.0, "with a mark in front");
}

/// All that is good in a file stays, whatever is bad in one line of it.
#[test]
fn one_bad_line_costs_one_thing_only() {
    let mut l = Life::new(monday());
    let text = at_home().replace("mood 41.5", "mood x");
    l.again(monday(), Some(&text));
    let m = &l.p.memory;
    assert_eq!((m.rope_best, m.catch_best, m.trips, m.souvenirs.len(), l.p.settings.size), (37, 42, 4, 2, 2));
}

/// Whoever gives it something new to remember is sent here: does save.rs write it, and is it in KEPT above and in `sane`?
#[test]
fn nothing_to_remember_is_forgotten_in_the_file() {
    let mut l = Life::new(monday());
    l.again(monday(), Some(KEPT));
    let Settings { size, sound, volume, bed, wake, roam, talk, autostart, clingy, sass, claw } = l.p.settings.clone();
    assert_eq!((size, sound, volume, bed, wake, roam, talk, autostart, clingy, sass, claw), (2, true, 0.4, 1380, 480, false, true, true, 2, 2, true));
    let Memory { born, meals, touched, rope_best, catch_best, jumps, lag, record, trips, trip, home, souvenirs, gift, greeted, hellos, torn, knows, quiet, edge, today, pinches, found, deeds, mark, skin, tale, rare, sulks, leave, wear, grow, town } = l.p.memory.clone();
    let balked = Sulks { asked: 9, last: 1_800_220_000.0, day: 20836, times: 3, waits: 5, balked: true, row: 0, told: 1_800_221_000.0, cut: true, meek: 1_800_400_000.0 };
    assert_eq!((rare, sulks, leave), (4, balked, [1_800_150_000.0, 1_800_160_000.0]));
    assert_eq!(wear, 2);
    let kept = Grow {
        id: 812_345_678_901_234, young: true, up: 7, stage: 1, day: 20836, got: 5, did: 3, days: 12, made: 88, spent: 40, today: 9, own: vec![0, 5], set: vec![5, 35], out: true,
        class: 5, class_day: 20836, ail: Some((1, 1_800_240_000.0)), ail_day: 20836, owes: true, spare: vec!["x.hill 7 reeds".into()],
        pages: vec![Page { day: 20835, what: 103, n: 7 }, Page { day: 20836, what: 1, n: 17 }],
        moments: vec![Moment { day: 20824, kind: 1, wear: 0, stage: 2 }, Moment { day: 20835, kind: 4, wear: 8, stage: 1 }],
        temper: (1, 20830), told: [20834, 20801, 20802, 20803, 0, 0, 0, 0, 0], late: [2026, 20831, 20820], came: [20832, 6],
    };
    assert_eq!(grow, kept);
    let been = Visitor { day: 20830, species: 2, name: [0, 1], wear: 3, stage: 2, temper: 4, gift: 5, door: 8 };
    assert_eq!(town, Town { name: [3, 1], open: true, door: 99, day: 20829, sent: vec![5, 6], shut: vec![7], guests: vec![been] });
    if let (Some(gym), Some(read)) = (find("gym"), find("read")) {
        assert_eq!([deeds[gym], deeds[read]], [Past { times: 3, far: 120, last: 1_800_200_000.0, step: 3, day: 20835 }, Past { times: 2, far: 9, last: 1_800_210_000.0, step: 2, day: 20836 }]);
        assert_eq!((mark, tale), (Some((gym, 1_800_236_000.0)), Some((read, 20836))));
    }
    assert_eq!(skin, find("belly").map(|k| (k, 1_800_236_400.0)));
    assert_eq!((born, meals, touched, rope_best, catch_best, jumps, lag), (1_799_000_000.0, 12, 345, 37, 42, 678, 33.5));
    assert_eq!((record, trips, home, souvenirs, gift, greeted, hellos, torn), (20836, 4, 1_800_100_000.0, vec![3, 1], Some(6), 20836, 7, 20819));
    assert_eq!((knows, quiet, edge, today, pinches, found), (5, 1_800_237_600.0, 1, 20836, 17, 20833));
    let Trip { from, until, total, calls, missed, called, letters, letter, answer, snack, lamp, marks } = trip.expect("it is out");
    assert_eq!((from, until, total, calls, missed, called), (1_800_233_000.0, 1_800_236_000.0, 3600.0, 2, 1, 1_800_233_500.0));
    assert_eq!((letters, letter, answer, snack, lamp, marks), (2, 3, 1_800_234_100.0, true, true, 9));
}
