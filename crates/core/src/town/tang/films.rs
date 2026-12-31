//! Pictures of the pond without a page: what whoever works on it looks at. They are written where GAGA_FILM says, one sheet for each scene.
//!
//!   GAGA_FILM=/tmp/pond cargo test --profile quick -p gaga-core --lib -- tang::films --ignored --nocapture
use super::*;
use crate::canvas::{ink, round_box};
use crate::text;
use crate::util::Now;

pub const T: f64 = 1e12;

pub struct Film {
    pub t: Tang,
    pub now: f64,
    size: [usize; 2],
    pics: Vec<Canvas>,
    pub took: Vec<f64>,
}
/// Where they stand, what they are: [x, y, wear, age].
pub fn pond(all: &[[i32; 4]], me: usize) -> Tang {
    let mut t = Tang::new("", 5, Now::default());
    t.tick(T, 0.016);
    t.greets(77);
    t.been = true;
    t.hear(&[1.0, 1.0, me as f64, T, 9.0]);
    for (k, [x, y, wear, age]) in all.iter().enumerate() {
        t.hear(&[11.0, k as f64, 1.0, k as f64, 5.0, *wear as f64, *age as f64, 0.0, *x as f64, *y as f64, 0.0]);
    }
    while t.tells().is_some() {}
    t
}
/// Twenty of them, in no order that anybody could see.
pub fn crowd(n: usize) -> Vec<[i32; 4]> {
    (0..n as i32).map(|k| [90 + (k * 379) % 830, 110 + (k * 223) % 640, (k * 5) % 9, [2, 2, 1, 2, 0][k as usize % 5]]).collect()
}
impl Film {
    /// As on a phone, or as on a desk.
    pub fn new(mut t: Tang, phone: bool) -> Self {
        let size = if phone { [390, 720] } else { [1280, 740] };
        let [w, h] = size.map(|v| v as f32);
        let unit = (w / 10.3).min(h / 5.6).min(110.0);
        let deep = ((h - 2.9 * unit) / 8.0).min(unit * 1.7);
        t.looks(View { left: (w - 10.0 * unit) / 2.0, top: 2.6 * unit, unit, deep }, 1.0);
        Film { t, now: T, size, pics: (0..ALL).map(|_| Canvas::default()).collect(), took: Vec::new() }
    }
    pub fn hear(&mut self, m: &[f64]) {
        self.t.hear(m);
    }
    pub fn runs(&mut self, secs: f32) {
        for _ in 0..(secs * 60.0).round() as usize {
            self.now += 1000.0 / 60.0;
            self.t.tick(self.now, 1.0 / 60.0);
            self.t.cues();
        }
    }
    /// All of it as people see it now.
    pub fn shot(&mut self) -> Canvas {
        let [w, h] = self.size;
        let v = self.t.view;
        self.t.ones.iter_mut().flatten().for_each(|o| o.since = 9.0);
        loop {
            let began = std::time::Instant::now();
            let Some((k, c)) = self.t.draw() else { break };
            self.pics[k] = Canvas { px: c.px.clone(), w: c.w, h: c.h, ..Canvas::default() };
            if k < CORN {
                self.took.push(began.elapsed().as_secs_f64() * 1000.0);
            }
        }
        let mut c = Canvas::new(w, h);
        for y in 0..h {
            let k = y as f32 / h as f32;
            let col = if k < 0.12 { [191, 225, 227] } else if k < 0.17 { [165, 203, 163] } else { [185 - (42.0 * k) as u8, 226 - (21.0 * k) as u8, 223 - (18.0 * k) as u8] };
            c.px[y * w..][..w].fill([col[0], col[1], col[2], 255]);
        }
        let seen = self.t.seen();
        let mut all: Vec<usize> = (0..ALL).filter(|k| seen[*k][0] > 0.0).collect();
        all.sort_by(|a, b| seen[*a][8].total_cmp(&seen[*b][8]));
        let line = self.t.line();
        let mut cord = line.map(|l| (if l.0 { 4.61 } else { 4.45 }, l.1));
        let mut ropes = |c: &mut Canvas, near: f32| {
            if let Some((_, p)) = cord.take_if(|q| q.0 <= near) {
                p.windows(2).for_each(|q| {
                    let mid = (q[0] + q[1]) * 0.5;
                    c.shape(mid, q[0].distance(q[1]) * 0.5 + 4.0, ink(0xB0713A, 1.0), |p| crate::canvas::capsule(p, q[0] - mid, q[1] - mid, 2.2));
                });
            }
        };
        for &k in &all {
            let [_, x, y, up, size, .., near] = seen[k];
            ropes(&mut c, near);
            c.wash(vec2(x, y), 0.6 * v.unit, |p| (0x4A2C14, 0.28 * (1.0 - (p / vec2(0.55, 0.12) / v.unit / size * (1.0 + up / v.unit)).length()).max(0.0)));
            let q = &self.pics[k];
            c.lay(q, (x - q.w as f32 * 0.5).round() as i32, (y - up - (one::UP * v.unit).floor()).round() as i32, 1.0);
        }
        ropes(&mut c, 99.0);
        for &k in &all {
            let words = self.t.words(k);
            if !words.is_empty() {
                let [_, x, y, _, size, ..] = seen[k];
                let wide = text::measure(words, 14.0);
                let mid = vec2(x.clamp(wide.x * 0.5 + 12.0, w as f32 - wide.x * 0.5 - 12.0), y - 2.1 * size * v.unit - 14.0);
                c.shape(mid, wide.x * 0.5 + 14.0, ink(0xFFFAF0, 1.0), |p| round_box(p, vec2(wide.x * 0.5 + 9.0, 13.0), 12.0));
                text::write(&mut c, mid - wide * 0.5, 14.0, ink(0x45301F, 1.0), words);
            }
        }
        c
    }
}
/// `at`: seconds after the last one. `cut`: left, top, right, bottom of the page, as parts of it.
pub fn sheet(name: &str, f: &mut Film, at: &[f32], cut: [f32; 4], cols: usize, mut before: impl FnMut(&mut Film, usize)) {
    let Ok(dir) = std::env::var("GAGA_FILM") else { return };
    let [w, h] = f.size.map(|v| v as f32);
    let (x, y, wide, high) = ((cut[0] * w) as i32, (cut[1] * h) as i32, ((cut[2] - cut[0]) * w) as usize, ((cut[3] - cut[1]) * h) as usize);
    let mut all = Canvas::new(cols * (wide + 4), at.len().div_ceil(cols) * (high + 4));
    for (i, s) in at.iter().enumerate() {
        before(f, i);
        f.runs(*s);
        let shot = f.shot();
        let mut one = Canvas::new(wide, high);
        one.lay(&shot, -x, -y, 1.0);
        text::write(&mut one, vec2(4.0, 2.0), 13.0, ink(0x45301F, 0.6), &format!("{:.2}", (f.now - T) / 1000.0));
        all.lay(&one, (i % cols * (wide + 4)) as i32, (i / cols * (high + 4)) as i32, 1.0);
    }
    std::fs::write(format!("{dir}/{name}.png"), crate::png::write(&all)).unwrap();
}

fn corn(f: &mut Film, who: &[usize], at: [i32; 2], seed: f64) {
    let now = f.now;
    f.hear(&[7.0, 1.0, who[0] as f64, at[0] as f64, at[1] as f64, seed, now]);
    for (i, w) in who.iter().enumerate() {
        let o = f.t.ones[*w].as_ref().unwrap().at * 100.0;
        let a = 2.4 * i as f64;
        f.hear(&[8.0, 1.0, *w as f64, now]);
        f.hear(&[2.0, *w as f64, o.x.round() as f64, o.y.round() as f64, (at[0] as f64 + a.cos() * 95.0).round(), (at[1] as f64 + a.sin() * 45.0).round(), now]);
    }
}
fn rope(f: &mut Film, who: &[usize]) -> f64 {
    let (n, from) = (who.len(), f.now + 3000.0);
    let mut m = vec![9.0, 1.0, from];
    m.extend(who.iter().map(|w| *w as f64));
    f.hear(&m);
    for (i, w) in who.iter().enumerate() {
        let many = if n >= 4 { n - 2 } else { n };
        let k = if n >= 4 { i as i32 - 2 } else { i as i32 };
        let apart = (560.0 / many as f64).min(120.0);
        let to = if n >= 4 && i < 2 { [[110.0, 890.0][i], 460.0] } else { [(500.0 + (k as f64 - (many as f64 - 1.0) / 2.0) * apart).round(), 460.0 + (k % 2) as f64 * if many > 5 { 22.0 } else { 4.0 }] };
        let o = f.t.ones[*w].as_ref().unwrap().at * 100.0;
        let now = f.now;
        f.hear(&[2.0, *w as f64, o.x.round() as f64, o.y.round() as f64, to[0], to[1], now]);
    }
    from
}

#[test]
#[ignore]
fn films() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let go = |n: &str| only.is_empty() || only.split(',').any(|o| o == n);
    if go("acts") {
        let mut f = Film::new(pond(&std::array::from_fn::<_, 8, _>(|k| [100 + 230 * (k as i32 % 4), 100 + 560 * (k as i32 / 4), 0, 2]), 19), false);
        f.runs(0.6);
        (0..8).for_each(|k| f.hear(&[3.0, k as f64, k as f64, T + 600.0]));
        sheet("acts", &mut f, &[0.25; 15], [0.0, 0.1, 0.9, 1.0], 3, |_, _| {});
    }
    if go("comes") {
        let mut f = Film::new(pond(&[[330, 330, 2, 2], [470, 200, 0, 1], [800, 600, 4, 2]], 2), false);
        f.runs(0.5);
        f.hear(&[11.0, 5.0, 1.0, 3.0, 9.0, 3.0, 2.0, 0.0, 170.0, 300.0, 1.0]);
        sheet("comes", &mut f, &[0.4, 0.4, 0.4, 0.4, 0.35, 0.1, 0.1, 0.3, 0.5, 0.6], [0.0, 0.15, 0.6, 0.8], 3, |_, _| {});
    }
    if go("bump") {
        let mut f = Film::new(pond(&[[180, 400, 0, 2], [480, 410, 3, 2], [600, 400, 0, 1], [715, 420, 5, 2]], 0), false);
        f.runs(0.3);
        f.hear(&[2.0, 0.0, 180.0, 400.0, 470.0, 400.0, T + 300.0]);
        sheet("bump", &mut f, &[0.85, 0.12, 0.05, 0.05, 0.05, 0.07, 0.1, 0.12, 0.2, 0.4, 0.7, 0.9], [0.1, 0.25, 0.8, 0.8], 3, |_, _| {});
    }
    if go("pinch") {
        let mut f = Film::new(pond(&[[300, 400, 0, 2], [500, 400, 2, 2], [760, 420, 0, 1], [632, 400, 4, 2]], 2), false);
        f.runs(0.4);
        let pull = |f: &mut Film, who: f64, from: f64, side: f64, x: f64, y: f64| {
            let now = f.now;
            f.hear(&[5.0, who, from, side, x, y, now]);
        };
        f.hear(&[2.0, 0.0, 300.0, 400.0, 368.0, 408.0, T + 400.0]);
        sheet("pinch", &mut f, &[0.45, 0.3, 0.3, 0.4, 0.4, 0.4, 0.08, 0.08, 0.1, 0.15, 0.2, 0.4, 0.5, 0.5, 0.4], [0.12, 0.25, 0.78, 0.8], 3, |f, i| {
            match i {
                1 => pull(f, 1.0, 0.0, 1.0, -15.0, 5.0),
                2 => pull(f, 1.0, 0.0, 1.0, -40.0, 12.0),
                3 => pull(f, 1.0, 0.0, 1.0, -58.0, 5.0),
                4 => pull(f, 1.0, 3.0, 0.0, 50.0, 0.0),
                5 => pull(f, 1.0, 0.0, 1.0, -58.0, -8.0),
                6 => (f.hear(&[6.0, 1.0, 0.0, 1.0, 0.0]), pull(f, 1.0, 3.0, 0.0, 58.0, 10.0)).1,
                11 => f.hear(&[6.0, 1.0, 3.0, 0.0, 0.0]),
                _ => {}
            }
        });
    }
    for (name, who, seed) in [("corn2", &[0, 1][..], 4.0), ("corn5", &[0, 1, 2, 3, 4][..], 3.0), ("corn1", &[0][..], 2.0), ("corn8", &[0, 1, 2, 3, 4, 5, 6, 7][..], 2.0)] {
        if go(name) {
            let mut f = Film::new(pond(&[[640, 400, 0, 2], [330, 450, 3, 2], [520, 260, 0, 1], [700, 560, 6, 2], [300, 300, 0, 0], [760, 300, 1, 2], [200, 500, 0, 2], [840, 470, 2, 1]], 19), false);
            f.runs(0.3);
            corn(&mut f, who, [500, 420], seed);
            sheet(name, &mut f, &[0.7, 0.6, 0.6, 0.4, 0.3, 0.12, 0.08, 0.08, 0.1, 0.15, 0.2, 0.4, 0.6, 0.6, 0.5], [0.1, 0.12, 0.9, 0.82], 3, |_, _| {});
        }
    }
    for (name, n) in [("rope8", 8), ("rope2", 2)] {
        if go(name) {
            let mut f = Film::new(pond(&crowd(n), 19), false);
            f.runs(0.3);
            let who: Vec<usize> = (0..n).collect();
            let from = rope(&mut f, &who);
            f.runs(3.0 + 1.1);
            let beat = f.t.rope.as_ref().unwrap().beat(28);
            sheet(&format!("{name}-a"), &mut f, &[0.12, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12], [0.0, 0.1, 1.0, 0.85], 3, |_, _| {});
            let on = ((beat - f.now) / 1000.0) as f32;
            assert!(from < f.now);
            sheet(&format!("{name}-b"), &mut f, &[on - 0.3, 0.1, 0.12, 0.14, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12, 0.15, 0.3, 0.5, 0.2, 0.15, 0.15, 0.3, 0.7], [0.0, 0.1, 1.0, 0.85], 3, |f, i| if i == 3 {
                let now = f.now;
                f.hear(&[10.0, 1.0, if n > 3 { 4.0 } else { 0.0 }, 28.0, now]);
            });
        }
    }
    if go("alone") {
        let mut f = Film::new(pond(&[[380, 420, 3, 2]], 0), false);
        sheet("alone", &mut f, &[6.0, 3.0, 9.0, 1.5, 9.5, 1.3, 10.6, 1.0, 1.0, 2.0], [0.1, 0.2, 0.95, 0.82], 3, |_, _| {});
    }
    if go("crowd") {
        for phone in [true, false] {
            let mut f = Film::new(pond(&crowd(20), 0), phone);
            f.runs(1.0);
            f.shot();
            f.took.clear();
            for k in 0..20 {
                let o = f.t.ones[k].as_ref().unwrap().at * 100.0;
                let now = f.now;
                f.hear(&[2.0, k as f64, o.x.round() as f64, o.y.round() as f64, 100.0 + (k as f64 * 577.0) % 800.0, 100.0 + (k as f64 * 311.0) % 650.0, now]);
            }
            sheet(if phone { "crowd-phone" } else { "crowd-desk" }, &mut f, &[0.5, 0.6, 1.0, 3.0], [0.0, 0.0, 1.0, 1.0], if phone { 4 } else { 2 }, |_, _| {});
            let n = f.took.len() as f64;
            println!("phone {phone}: a picture takes {:.2} ms, unit {:.0}", f.took.iter().sum::<f64>() / n, f.t.view.unit);
        }
    }
}
/// How long a picture takes, by its steps.
#[test]
#[ignore]
fn takes() {
    let mut f = Film::new(pond(&crowd(20), 0), true);
    f.runs(1.0);
    f.shot();
    let t = &mut f.t;
    let ms = |b: std::time::Instant| b.elapsed().as_secs_f64() * 1000.0;
    let (w, h) = one::size(76.0);
    t.raster.resize(w, h);
    let mut all = [0.0; 4];
    for k in 0..200 {
        let o = t.ones[k % 20].as_ref().unwrap();
        let cam = crate::rig::Cam::new(w as f32 * 0.5, one::feet(76.0), 76.0, crate::rig::TILT);
        let b = std::time::Instant::now();
        t.sheet.clear(w, h);
        all[0] += ms(b);
        let b = std::time::Instant::now();
        t.rig.bend(&o.pose, &o.soft, &cam);
        all[1] += ms(b);
        let b = std::time::Instant::now();
        t.rig.draw(&mut t.raster, &mut t.sheet.px, &o.pose, true, 76.0);
        all[2] += ms(b);
        let b = std::time::Instant::now();
        o.draw(&mut t.rig, &mut t.raster, &mut t.sheet, 76.0);
        // (The first of its kind has to be made.)
        if k < 20 { println!("{} wears {}: {:.1}", k, o.card.wear, ms(b)) } else { all[3] += ms(b) * 200.0 / 180.0 }
    }
    println!("clear, bend, draw, all of it: {:.2?}", all.map(|a| a / 200.0));
    let b = std::time::Instant::now();
    (0..600).for_each(|i| t.tick(T + 2000.0 + i as f64 * 16.7, 0.0167));
    println!("a tick with twenty: {:.3}", ms(b) / 600.0);
}
