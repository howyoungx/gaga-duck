//! What it saves: pictures nobody can tell apart are not drawn, what has not changed is not handed on, and what it has
//! drawn asleep it does not draw again. And nobody can see that.
use gaga_core::acts;
use gaga_core::canvas::Canvas;
use gaga_core::glam::Vec2;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::util::Now;

#[path = "common/honest.rs"]
mod honest;
use honest::Seen;

struct Life {
    p: Pet,
    now: Now,
    /// So many seconds ago somebody touched the computer.
    quiet: f32,
    /// Pictures so far.
    n: usize,
}

impl Life {
    /// An act that has just begun, on a screen of this fineness; in the evening.
    fn new(act: &str, with: &str, scale: f32) -> Life {
        let now = Now { unix: 1.79e9, hour: 23, minute: 0, month: 12, day: 26, weekday: 6 };
        let mut p = Pet::new(5, now);
        p.areas = vec![screen(scale)];
        p.spot = Vec2::new(1200.0, 900.0) * scale;
        p.memory.born = 1.78e9;
        p.come_home();
        let mut l = Life { p, now, quiet: 10.0, n: 0 };
        l.beat();
        l.p.play(acts::by_name(act, with).unwrap(), 0.0);
        l
    }
    /// One picture, when it wants it. Returns how long it has waited for that.
    fn beat(&mut self) -> f32 {
        let dt = 1.0 / self.p.pace().max(1.0);
        self.now = self.now.later(dt as f64);
        self.p.world.quiet = self.quiet;
        self.p.tick(dt, self.now);
        self.n += 1;
        dt
    }
    /// So many seconds. Returns when each picture was drawn.
    fn go(&mut self, secs: f32) -> Vec<f32> {
        let (mut t, mut all) = (0.0, Vec::new());
        while t < secs {
            t += self.beat();
            self.p.frame();
            all.push(t);
        }
        all
    }
    fn pinch(&mut self, x: f32, y: f32) {
        let at = self.p.spot + Vec2::new(x, -y) * self.p.unit();
        self.p.pointer(Pointer::Down(at));
        self.p.pointer(Pointer::Move(at + Vec2::new(0.09, -0.06) * self.p.unit()));
    }
    fn let_go(&mut self) {
        let at = self.p.spot;
        self.p.pointer(Pointer::Up(at));
    }
}

fn screen(scale: f32) -> Area {
    Area { x: 0.0, y: 0.0, w: 1920.0 * scale, h: 1040.0 * scale, scale }
}

/// What two pictures of the same moment have in common: the mean difference of all pixels with anything on them (steps out
/// of 255), and the share of those that differ by more than 32.
fn differ(a: &Canvas, b: &Canvas) -> (f32, f32) {
    assert_eq!((a.w, a.h), (b.w, b.h));
    let (mut n, mut sum, mut far) = (0u32, 0u32, 0u32);
    for (p, q) in a.px.iter().zip(&b.px).filter(|(p, q)| p[3].max(q[3]) > 0) {
        let d = (0..4).map(|i| p[i].abs_diff(q[i])).max().unwrap();
        (n, sum, far) = (n + 1, sum + d as u32, far + (d > 32) as u32);
    }
    (sum as f32 / n as f32, far as f32 / n as f32)
}

#[test]
fn a_picture_says_where_it_has_changed() {
    for (act, with, secs, hand, scale) in [("idle", "", 14.0, true, 1.0), ("sleep", "", 9.0, true, 1.0), ("sleep", "asleep night", 24.0, true, 1.5), ("rope", "", 3.0, false, 1.0), ("catch", "", 3.0, false, 1.0), ("feed", "", 4.0, false, 1.5), ("egg", "", 9.0, true, 1.0), ("bye", "", 4.0, false, 1.0), ("walk", "", 5.0, false, 1.0)] {
        let mut l = Life::new(act, with, scale);
        let mut last = Seen::default();
        let (mut t, mut looked, mut all) = (0.0, 0, 0);
        while t < secs {
            // Now and then somebody pinches it, and it says something.
            match l.n % 90 {
                60 if hand => l.pinch(0.1, 0.9),
                75 if hand => l.let_go(),
                _ => {}
            }
            t += l.beat();
            let f = l.p.frame();
            let [a, b] = last.next(&f, &format!("{act} {with}, {t:.2} s"));
            (looked, all) = (looked + a + b, all + 2 * f.body.px.len());
        }
        let share = looked as f32 / all as f32;
        println!("{act} {with} at {scale}: {:.1}% of all pixels", share * 100.0);
        // (Nothing is far from the edges of the small picture of the catch game: chicks at both sides, snacks above, shades below.)
        let most = if act == "catch" { 0.80 } else { 0.75 };
        assert!(share < most, "{act} {with}: whoever shows it has to look at {:.0}% of all pixels", share * 100.0);
    }
}

#[test]
fn asleep_it_turns_pages_and_nobody_can_tell() {
    // Two of them live the same life. One draws everything from scratch.
    let (mut a, mut b) = (Life::new("sleep", "asleep night", 2.0), Life::new("sleep", "asleep night", 2.0));
    let (mut t, mut all, mut turned, mut sum, mut worst) = (0.0, Vec::new(), 0, (0.0, 0.0), (0.0f32, 0.0f32));
    while t < 45.0 {
        t += a.beat();
        b.beat();
        b.p.redraw();
        all.push(t);
        let (shown, drawn) = (a.p.frame().body.clone(), b.p.frame().body);
        if a.p.pages().2 && t > 15.0 {
            let (mean, far) = differ(&shown, drawn);
            // (A print on the quilt that lies a third of a pixel beside its place is already a step off.)
            assert!(mean < 2.0 && far < 0.01, "after {t:.1} s: a page that is {mean:.2} steps off, {:.2}% of it by more than 32", far * 100.0);
            (turned, sum, worst) = (turned + 1, (sum.0 + mean, sum.1 + far), (worst.0.max(mean), worst.1.max(far)));
        }
    }
    let late = all.iter().filter(|t| **t > 15.0).count();
    // Now and then there is more to see than its breath: one eye opens, or it kicks its quilt off.
    let full = (15..45).filter(|s| all.iter().filter(|t| **t as usize == *s).count() > 8).count();
    println!("{turned} of {late} pictures were pages, {:.2} steps off ({:.2} at most), {:.2}% of them by more than 32 ({:.2}%)", sum.0 / turned as f32, worst.0, sum.1 / turned as f32 * 100.0, worst.1 * 100.0);
    assert!(late <= 8 * 30 && full <= 3, "{late} pictures in half a minute, and more than eight in {full} of its seconds");
    assert!(turned * 5 > late * 2, "only {turned} of {late} pictures came from the book");
}

#[test]
fn after_a_page_all_may_look_a_little_different() {
    // People look at a page, and somebody clicks beside it on its bed. What was drawn last is not quite what they see, so
    // it is not enough to tell what has moved since then: some of the page would be left behind.
    for pages in [1, 9] {
        let (mut l, mut seen, mut n) = (Life::new("sleep", "asleep night", 1.0), Seen::default(), 0);
        while n < pages {
            l.beat();
            seen.next(&l.p.frame(), "asleep");
            n += l.p.pages().2 as usize;
            assert!(l.n < 600, "it turns no pages");
        }
        assert!(l.p.pages().2, "the last one was drawn");
        l.p.pointer(Pointer::Down(l.p.spot + Vec2::new(-0.9, -0.2) * l.p.unit()));
        for i in 0..6 {
            l.beat();
            seen.next(&l.p.frame(), &format!("after {pages} pages a click, picture {i}"));
            assert!(!l.p.pages().2, "it is a page, picture {i}");
        }
    }
}

#[test]
fn whoever_touches_it_sees_no_page_any_more() {
    let (mut a, mut b) = (Life::new("sleep", "asleep night", 1.0), Life::new("sleep", "asleep night", 1.0));
    for l in [&mut a, &mut b] {
        l.go(20.0);
        assert!(l.p.pages().0 > 4, "{:?}", l.p.pages());
    }
    // A pinch, another screen, up in the morning: from the very next picture on it is drawn as if there had never been any.
    type Do = fn(&mut Life);
    let does: [(&str, Do); 3] = [
        ("pinched", |l| l.pinch(-0.5, 0.6)),
        ("on a finer screen", |l| { l.let_go(); l.p.areas = vec![screen(1.5)]; }),
        ("up in the morning", |l| { l.now.hour = 9; l.p.play(acts::by_name("idle", "").unwrap(), 0.3); }),
    ];
    for (what, act) in does {
        for l in [&mut a, &mut b] {
            l.go(6.0);
            act(l);
        }
        for i in 0..6 {
            a.beat();
            b.beat();
            b.p.redraw();
            let (mean, far) = differ(a.p.frame().body, b.p.frame().body);
            assert!(mean < 0.5 && far < 0.003, "{what}, picture {i}: {mean:.2} steps off, {:.2}% by more than 32", far * 100.0);
            assert!(!a.p.pages().2, "{what}, picture {i}: it is a page");
        }
    }
    assert_eq!(a.p.pages(), (0, 0, false));
}

#[test]
fn so_many_pictures_and_not_one_more() {
    let mut l = Life::new("idle", "", 1.0);
    l.go(8.0);
    // Beside somebody at work, and when nobody has touched the computer for a while.
    let busy = l.go(60.0).len() as f32 / 60.0;
    l.quiet = 60.0;
    l.go(2.0);
    let left = l.go(60.0).len() as f32 / 60.0;
    println!("{busy:.1} pictures a second, and {left:.1} when nobody is there");
    assert!(busy < 19.0 && left < 13.0, "{busy:.1} pictures a second, and {left:.1} when nobody is there");
    // A hand on it gets all there is, also when it keeps still for so long that nobody seems to be there; hidden, none.
    l.pinch(0.1, 0.9);
    let held = l.go(3.0);
    assert!(held.len() >= 180, "{} pictures in three seconds", held.len());
    l.let_go();
    l.p.hidden = true;
    assert_eq!(l.p.pace(), 0.0);
}
