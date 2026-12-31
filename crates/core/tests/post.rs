//! It is sent on a visit, and gets its slip back.
mod common;
use common::*;
use gaga_core::acts::{self, post};
use gaga_core::menu::id;
use gaga_core::pet::Ask;
use gaga_core::town::card::{self, Paper, Slip};
use gaga_core::town::Mail;

/// One with a plate, on the desktop, that has been sent on a visit: and the slip for that, as a link.
fn sent() -> (Life, String) {
    let mut l = Life::new(monday());
    l.p.raises = true;
    l.quick(1.0, 0.1);
    (l.p.memory.town.name, l.p.memory.town.open, l.p.memory.town.door) = ([1, 1], true, 77);
    l.p.command(id::SEND);
    assert!(l.p.asks().contains(&Ask::Link));
    let Some(Paper::Card(c)) = card::unfold(&l.p.link()) else { panic!("that is no card") };
    l.p.linked(true);
    assert_eq!((l.p.memory.town.sent.as_slice(), l.p.doing()), (&[c.visit][..], "post"));
    l.quick(9.0, 1.0 / 30.0);
    let slip = Paper::Slip(Slip { to: c.door, visit: c.visit, species: 1, name: [0, 1], did: [3, 0, 0, 0], gift: 2, say: 1 });
    (l, card::link(&slip))
}

#[test]
fn its_slip_is_eaten_once_and_the_present_stays() {
    let (mut l, link) = sent();
    let own = l.p.memory.grow.has(25);
    assert!(!own && l.p.doing() != "post");
    post::nears(&mut l.p, true);
    assert_eq!(l.p.doing(), "gapes");
    // Cut short before the present is out: nothing is lost, and they can give it that once more.
    assert_eq!(l.p.mail(&link), Mail::Slip);
    l.quick(2.0, 1.0 / 30.0);
    assert_eq!(l.p.mail(&link), Mail::Shut, "it takes a second one while it eats the first");
    l.p.play(acts::by_name("idle", "").unwrap(), 0.2);
    assert_eq!(l.p.memory.town.sent.len(), 1);
    assert_eq!(l.p.mail(&link), Mail::Slip);
    let kept = l.p.save();
    assert!(!kept.contains("v1.") && !kept.contains("http"));
    l.quick(12.0, 1.0 / 30.0);
    assert!(l.p.memory.town.sent.is_empty() && l.p.memory.grow.has(25));
    assert_eq!(l.p.who(), gaga_core::town::words::name([0, 1]));
    assert!(!l.p.note().is_empty() && !l.p.save().contains("v1."));
    // The second time it is no more than paper.
    l.said.clear();
    l.p.memory.grow.own.retain(|n| *n != 25);
    assert_eq!(l.p.mail(&link), Mail::Slip);
    l.quick(6.0, 1.0 / 30.0);
    assert!(!l.p.memory.grow.has(25), "a slip counts twice");
    let not = post::SAYS.iter().find(|s| s.0 == "post.not").unwrap().1;
    assert!(l.said.iter().any(|s| not.contains(&s.1.as_str())), "{:?}", l.said);
}

#[test]
fn whatever_else_is_dropped_on_it_changes_nothing() {
    let (mut l, link) = sent();
    let kept = l.p.save();
    let half = &link[..link.len() / 2];
    for bad in ["", "嘎", "https://a.b/#how", half, &format!("{link}。"), &format!("{link}{link}"), &link.to_uppercase(), &"v1.".repeat(3000)] {
        assert_eq!(l.p.mail(bad), Mail::Shut, "{bad}");
        post::refuses(&mut l.p);
        assert_eq!(l.p.doing(), "post");
        l.quick(4.0, 1.0 / 30.0);
        post::nears(&mut l.p, true);
        l.quick(0.5, 1.0 / 30.0);
        post::nears(&mut l.p, false);
        assert_ne!(l.p.doing(), "gapes");
        l.quick(0.5, 1.0 / 30.0);
    }
    let what = |s: &str| s.lines().filter(|l| l.starts_with("x.") || l.starts_with("own")).map(String::from).collect::<Vec<_>>();
    assert_eq!(what(&l.p.save()), what(&kept));
}

/// It is out, or in bed, or hidden: nothing breaks, and it neither comes back for that nor gets up.
#[test]
fn it_may_have_no_time_for_mail() {
    let (mut l, link) = sent();
    for (what, with) in [("sleep", "asleep"), ("catch", "")] {
        l.p.play(acts::by_name(what, with).unwrap(), 0.0);
        l.quick(3.0, 1.0 / 30.0);
        let doing = l.p.doing();
        post::nears(&mut l.p, true);
        assert_eq!(l.p.mail(&link), Mail::Shut);
        post::refuses(&mut l.p);
        assert_eq!(l.p.doing(), doing);
    }
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.p.hidden = true;
    assert_eq!(l.p.mail(&link), Mail::Shut);
    post::refuses(&mut l.p);
    assert_eq!(l.p.memory.town.sent.len(), 1);
}

/// On the page any of them comes home, and keeps what is its own.
#[test]
fn on_the_page_it_comes_home() {
    let (mut l, link) = sent();
    l.p.raises = false;
    assert_eq!(l.p.mail(&link), Mail::Slip);
    l.quick(9.0, 1.0 / 30.0);
    assert!(l.p.memory.grow.has(25) && l.p.memory.town.sent.is_empty());
    l.p.memory.grow.own.retain(|n| *n != 25);
    assert_eq!(l.p.mail(&link), Mail::Slip);
    l.quick(9.0, 1.0 / 30.0);
    assert!(!l.p.memory.grow.has(25));
}

/// It is seen from beginning to end in each of them, on a telephone, too; and nothing is left when it is cut short.
#[test]
fn each_of_them_plays_to_its_end() {
    for with in ["sends", "reply", "eats", "eats:0", "home", "home:0", "not", "no"] {
        let mut l = Life::new(monday());
        l.p.raises = true;
        l.p.areas[0].w = 390.0;
        l.p.spot.x = 195.0;
        l.p.home = l.p.spot;
        l.p.play(acts::by_name("post", with).unwrap(), 0.2);
        let mut n = 0;
        while l.p.doing() == "post" {
            l.quick(1.0 / 30.0, 1.0 / 30.0);
            if n % 5 == 0 {
                l.p.frame();
            }
            n += 1;
            assert!(n < 330 && l.p.pose().head.is_finite(), "{with}");
        }
        assert!(n > 60, "{with}");
    }
}
