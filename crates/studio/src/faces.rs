//! Sheets to look at the face: every degree of the lids, every mien, what lies between two of them, where it looks.
//!
//!   studio face lids|miens|mixes|gaze|turns|pull|moods|beaks|close [OUT.png]     (miens OUT.png 74: as small as it gets)
//!   studio face tugs [OUT.png] [ZOOM]  flesh drawn as far as it goes, eight ways
//!   studio face blind [DIR]           pictures without words, for people who have never seen it
//!   studio face held [OUT.png]        eight moments in somebody's fingers, without words too: the real size, and larger
//!   studio face speed
use crate::{label, Play, Sheet};
use gaga_core::canvas::Canvas;
use gaga_core::face::{Eye, Face};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::life::Life;
use gaga_core::mien;
use gaga_core::mood::Mood;
use gaga_core::pet::{Area, Pointer};
use gaga_core::pose::Pose;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Region, Rig, TILT};
use gaga_core::soft::Soft;
use gaga_core::util::{smooth, Now};

const LIGHT: [u8; 3] = [255; 3];
const DARK: [u8; 3] = [30, 32, 40];

/// A window on the duck: `at` is the spot in its middle, `cell` its left, top, width and height.
struct Studio {
    s: Sheet,
    rig: Rig,
}

impl Studio {
    fn new(w: usize, h: usize, bg: [u8; 3]) -> Self {
        Studio { s: Sheet::new(w, h, bg), rig: Rig::new() }
    }
    fn fill(&mut self, [x, y, w, h]: [i32; 4], c: [u8; 3]) {
        for j in y.max(0)..(y + h).min(self.s.h as i32) {
            for i in x.max(0)..(x + w).min(self.s.w as i32) {
                self.s.px[j as usize * self.s.w + i as usize] = c;
            }
        }
    }
    fn paint(&mut self, p: &Pose, at: Vec3, unit: f32, cell: [i32; 4]) {
        self.bent(p, &Soft::default(), at, unit, cell);
    }
    fn bent(&mut self, p: &Pose, soft: &Soft, at: Vec3, unit: f32, [x, y, w, h]: [i32; 4]) {
        let q = Cam::new(0.0, 0.0, unit, TILT).at(at);
        let cam = Cam::new((w as f32 * 0.5 - q.x).round(), (h as f32 * 0.5 - q.y).round(), unit, TILT);
        let mut r = Raster::new(w as usize, h as usize);
        let mut c = Canvas::new(w as usize, h as usize);
        self.rig.bend(p, soft, &cam);
        self.rig.draw(&mut r, &mut c.px, p, true, unit);
        self.s.lay(&c, x, y, [x, y, x + w, y + h]);
    }
}

fn face(f: Face) -> Pose {
    Pose { face: f, ..Pose::default() }
}

/// Between the eyes, and the eye on the right of the picture.
const MIDDLE: Vec3 = Vec3::new(0.0, 1.21, 0.55);
const EYE: Vec3 = Vec3::new(0.338, 1.275, 0.50);

/// Three ways to shut an eye, from open to shut: at the real size, and one eye close up.
fn lids(out: &str) {
    const N: usize = 13;
    let ways: [(&str, fn(f32) -> Eye); 3] = [
        ("BLINK", |t| Eye::OPEN.mix(Eye::OPEN.shut(), t)),
        ("SMILE", |t| Eye::OPEN.mix(Eye::HAPPY, t)),
        ("SLEEPY", |t| Eye { tilt: 0.14, ..Eye::OPEN.mix(Eye::ASLEEP, t) }),
    ];
    let (w, small, big) = (146, 112, 172);
    let row = 18 + small + big;
    let mut s = Studio::new(w as usize * N, row as usize * 3, LIGHT);
    for (j, (name, way)) in ways.into_iter().enumerate() {
        let y = j as i32 * row;
        for i in 0..N {
            let (x, t) = (i as i32 * w, i as f32 / (N - 1) as f32);
            let p = face(Face::both(way(t)));
            s.paint(&p, MIDDLE, 100.0, [x, y + 18, w, small]);
            s.paint(&p, EYE, 460.0, [x, y + 18 + small, w, big]);
            label(&mut s.s, x as usize + 6, y as usize + 5, &format!("{name} {:.0}", 100.0 - t * 100.0));
        }
    }
    s.s.save(out);
}

/// The beak: how far it is open, against how it smiles; then drawn to one side, with the tongue out, and pursed.
fn beaks(out: &str) {
    let (w, small, big) = (150, 96, 150);
    let opens = [0.0, 0.05, 0.10, 0.2, 0.33, 0.5, 0.75, 1.0];
    let rows = [(-1.0, 0.0, 0.0, 0.0), (-0.4, 0.0, 0.0, 0.0), (0.42, 0.0, 0.0, 0.0), (1.0, 0.0, 0.0, 0.0), (0.42, 1.0, 0.0, 0.0), (0.8, -0.6, 0.6, 0.0), (0.0, 0.8, 1.0, 0.0),
        (-0.2, 0.0, 0.0, 0.5), (-0.2, 0.0, 0.0, 1.0)];
    let mut s = Studio::new(w as usize * opens.len(), (small + big) as usize * rows.len(), LIGHT);
    for (j, (smile, wry, tongue, purse)) in rows.into_iter().enumerate() {
        for (i, beak) in opens.into_iter().enumerate() {
            let (x, y) = (i as i32 * w, j as i32 * (small + big));
            let p = Pose { beak, ..face(Face { smile, wry, tongue, purse, ..Face::CALM }) };
            s.paint(&p, Vec3::new(0.0, 1.12, 0.7), 100.0, [x, y, w, small]);
            s.paint(&p, Vec3::new(0.0, 1.06, 0.7), 270.0, [x, y + small, w, big]);
            label(&mut s.s, x as usize + 4, y as usize + 3, &format!("{beak:.2} {smile:.1} {wry:.1} {tongue:.1}"));
        }
    }
    s.s.save(out);
}

/// How long the duck takes to draw with every mien, at the usual size: the quickest of many tries.
fn speed() {
    let mut rig = Rig::new();
    let (w, h) = (350, 320);
    let (mut r, mut c) = (Raster::new(w, h), Canvas::new(w, h));
    let cam = Cam::new(w as f32 / 2.0, h as f32 - 45.0, 100.0, TILT);
    let mut best = [f64::MAX; mien::ALL.len()];
    for _ in 0..40 {
        for (b, (_, m)) in best.iter_mut().zip(mien::ALL) {
            let mut p = Pose::default();
            m.put(&mut p);
            c.clear(w, h);
            let t = std::time::Instant::now();
            rig.bend(&p, &Soft::default(), &cam);
            rig.draw(&mut r, &mut c.px, &p, true, 100.0);
            *b = b.min(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    let mut all: Vec<_> = best.iter().zip(mien::ALL).map(|(b, m)| (*b, m.0)).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.iter().for_each(|(b, name)| println!("{b:.2} ms  {name}"));
}

/// All miens at the real size, on light and on dark ground, and their heads twice as large.
fn miens(out: &str, unit: f32) {
    let all = mien::ALL;
    let (w, small, wide, big) = (186, 222, 232, 200);
    let (cols, fewer) = (10, 8);
    let (rows, more) = (all.len().div_ceil(cols) as i32, all.len().div_ceil(fewer) as i32);
    let all_wide = (w * cols as i32).max(wide * fewer as i32);
    let mut s = Studio::new(all_wide as usize, (rows * small * 2 + more * big) as usize, LIGHT);
    s.fill([0, rows * small, all_wide, rows * small], DARK);
    for (i, (name, m)) in all.iter().enumerate() {
        let mut p = Pose::default();
        m.put(&mut p);
        let (x, y) = ((i % cols) as i32 * w, (i / cols) as i32 * small);
        for k in 0..2 {
            s.paint(&p, Vec3::new(0.0, 1.05, 0.0), unit, [x, y + k * rows * small, w, small]);
        }
        label(&mut s.s, x as usize + 4, y as usize + 3, name);
        let (x, y) = ((i % fewer) as i32 * wide, rows * small * 2 + (i / fewer) as i32 * big);
        s.paint(&p, Vec3::new(0.0, 1.22, 0.55), 200.0, [x, y, wide, big]);
        label(&mut s.s, x as usize + 4, y as usize + 3, name);
    }
    s.s.save(out);
}

/// One eye of every mien, four times as large.
fn close(out: &str) {
    let w = 146;
    let mut s = Studio::new(w as usize * 14, mien::ALL.len().div_ceil(14) * 200, LIGHT);
    for (i, (name, m)) in mien::ALL.iter().enumerate() {
        let mut p = Pose::default();
        m.put(&mut p);
        let (x, y) = ((i % 14) as i32 * w, (i / 14) as i32 * 200);
        s.paint(&p, Vec3::new(0.338, 1.33, 0.50), 400.0, [x, y, w, 200]);
        label(&mut s.s, x as usize + 4, y as usize + 3, name);
    }
    s.s.save(out);
}

/// Where it looks: in eight directions, half way and all the way. Below: with the head going along, as in life.
fn gaze(out: &str) {
    let (w, small, big) = (172, 120, 150);
    let row = 16 + small + big;
    let mut s = Studio::new(w as usize * 12, row as usize * 2, LIGHT);
    for j in 0..2 {
        for i in 0..12 {
            // Around the clock, from the right; at the ends: straight at us, and a little to both sides.
            let a = (i as f32 - 1.0) * std::f32::consts::FRAC_PI_4;
            let look = match i {
                0 => Vec2::ZERO,
                9 => Vec2::X * -0.5,
                10 => Vec2::X * 0.5,
                11 => Vec2::Y * 0.5,
                _ => Vec2::from_angle(a),
            };
            let mut p = face(Face { look: look.into(), ..Face::CALM });
            if j == 1 {
                p.head = Vec3::new(look.y * 0.32, look.x * 0.55, 0.0) * 0.8;
            }
            let (x, y) = (i * w, j * row);
            s.paint(&p, MIDDLE, 100.0, [x, y + 16, w, small]);
            // The picture goes along with a head that turns.
            let at = Vec3::new(p.head.y * 0.5, 1.22 + p.head.x * 0.35, 0.55);
            s.paint(&p, at, 152.0, [x, y + 16 + small, w, big]);
            let [a, b] = look.to_array().map(|v| (v * 10.0).round() / 10.0 + 0.0);
            label(&mut s.s, x as usize + 4, y as usize + 3, &format!("{a:.1} {b:.1}"));
        }
    }
    s.s.save(out);
}

/// What lies between two miens: while one act glides over to the next, all of this is seen. Two pairs beside each other.
fn mixes(out: &str) {
    let pairs = [
        ("calm", "love"), ("love", "dizzy"), ("happy", "sad"), ("startled", "resigned"), ("sleepy", "laugh"), ("huffy", "smile"),
        ("asleep", "startled"), ("wronged", "tickled"), ("smug", "shy"), ("pinched", "yawn"), ("monday", "wink"), ("chewing", "keen"),
    ];
    // And at once, from one moment to the next: life.rs lets no eye jump. Sixty pictures a second.
    let jumps = [("calm", "love"), ("dizzy", "laugh"), ("startled", "tickled"), ("asleep", "surprised")];
    let (w, small, big) = (150, 104, 130);
    let row = 14 + small + big;
    let mut s = Studio::new(w as usize * 14 + 20, row as usize * (pairs.len() / 2 + jumps.len()), LIGHT);
    let mut cell = |x: i32, y: i32, p: &Pose, words: &str| {
        s.paint(p, MIDDLE, 100.0, [x, y + 14, w, small]);
        s.paint(p, Vec3::new(0.0, 1.22, 0.55), 134.0, [x, y + 14 + small, w, big]);
        label(&mut s.s, x as usize + 4, y as usize + 2, words);
    };
    let named = |i: i32, last: i32, a: &str, b: &str, n: String| format!("{} {n}", if i == 0 { a } else if i == last { b } else { "" });
    for (j, (a, b)) in pairs.into_iter().enumerate() {
        let (m, o) = (mien::by_name(a).unwrap(), mien::by_name(b).unwrap());
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let mut p = Pose::default();
            m.mix(&o, t).put(&mut p);
            cell(i * w + (j % 2) as i32 * (7 * w + 20), (j / 2) as i32 * row, &p, &named(i, 6, a, b, format!("{:.0}", t * 100.0)));
        }
    }
    for (j, (a, b)) in jumps.into_iter().enumerate() {
        let mut life = Life::default();
        let (m, o) = (mien::by_name(a).unwrap(), mien::by_name(b).unwrap());
        for i in 0..14 {
            let mut p = Pose::default();
            if i == 0 { m.put(&mut p) } else { o.put(&mut p) }
            life.settle(&mut p.face, 1.0 / 60.0);
            cell(i * w, (pairs.len() / 2 + j) as i32 * row, &p, &named(i, 13, a, b, format!("{:.0} MS", i as f32 / 0.06)));
        }
    }
    s.s.save(out);
}

/// Turned round, from facing us to past the side: the real size, and its head larger.
fn turns(out: &str) {
    const YAWS: [f32; 10] = [0.0, 0.4, 0.8, 1.0, 1.2, 1.4, 1.57, 1.75, 1.95, -1.57];
    let (w, small, big) = (200, 230, 230);
    let mut s = Studio::new(w as usize * YAWS.len(), (small + 2 * big) as usize, LIGHT);
    for (i, yaw) in YAWS.into_iter().enumerate() {
        let x = i as i32 * w;
        for (j, m) in [mien::CALM, mien::HAPPY].into_iter().enumerate() {
            let mut p = Pose { yaw, ..Pose::default() };
            m.put(&mut p);
            if j == 0 {
                s.paint(&p, Vec3::new(0.0, 1.0, 0.0), 100.0, [x, 0, w, small]);
            }
            s.paint(&p, Vec3::new(0.45 * yaw.sin(), 1.26, 0.3), 200.0, [x, small + j as i32 * big, w, big]);
        }
        label(&mut s.s, x as usize + 4, 3, &format!("{yaw:.2}"));
    }
    s.s.save(out);
}

/// The body and the face of a mood, `level` 0 to 100, as it wears them when it does nothing.
fn moody(level: f32) -> Pose {
    let now = Now::default();
    let mut m = Mood::new(now);
    m.set(level);
    m.off(0.0, now);
    let mut p = Pose::default();
    m.wear(&mut p);
    p
}

/// All moods from 100 down to 0 at the real size, and their heads larger.
fn moods(out: &str) {
    let (w, small, big) = (186, 222, 170);
    let mut s = Studio::new(w as usize * 11, (small + big) as usize, LIGHT);
    for i in 0..11 {
        let level = 100.0 - 10.0 * i as f32;
        let (x, p) = (i * w, moody(level));
        s.paint(&p, Vec3::new(0.0, 1.05, 0.0), 100.0, [x, 0, w, small]);
        s.paint(&p, Vec3::new(0.0, 1.20, 0.55), 165.0, [x, small, w, big]);
        label(&mut s.s, x as usize + 4, 3, &format!("{level:.0}"));
    }
    s.s.save(out);
}

/// For people who have never seen it, as files without a word in them: how it looks when it can hardly keep its eyes open
/// (the real size, twice and four times as large), and four moods, one by one and shuffled beside each other.
fn blind(dir: &str) {
    let mut p = Pose::default();
    mien::SLEEPY.put(&mut p);
    p.head += Vec3::new(-0.12, 0.0, 0.10);
    let mut s = Studio::new(1480, 480, LIGHT);
    s.paint(&p, Vec3::new(0.0, 1.0, 0.0), 100.0, [0, 0, 240, 480]);
    s.paint(&p, Vec3::new(0.0, 1.02, 0.0), 200.0, [240, 0, 460, 480]);
    s.paint(&p, Vec3::new(0.0, 1.20, 0.55), 400.0, [700, 0, 780, 480]);
    s.s.save(&format!("{dir}/sleepy.png"));
    // As it stands there, a while after its mood has changed; every time at the same moment.
    let still = |level: f32| {
        let mut p = Play::new(1.0, 800.0);
        p.pet.settings.talk = false;
        p.pet.mood.set(level);
        p.pet.play(gaga_core::acts::by_name("idle", "").unwrap(), 0.0);
        // However happy it is, it has nothing for us today.
        p.pet.memory.found = 1 << 20;
        p.run(7.0);
        p
    };
    let mut all = Sheet::new(4 * 230, 250, LIGHT);
    for (n, level) in [35.0, 90.0, 10.0, 65.0].into_iter().enumerate() {
        let mut p = still(level);
        let spot = p.pet.spot;
        let f = p.pet.frame();
        let mut s = Sheet::new(230, 250, LIGHT);
        let (x, y) = (115 - spot.x as i32 + f.x, 222 - spot.y as i32 + f.y);
        for sheet in [f.air, f.body] {
            s.lay(sheet, x, y, [0, 0, 230, 250]);
            all.lay(sheet, x + n as i32 * 230, y, [n as i32 * 230, 0, (n as i32 + 1) * 230, 250]);
        }
        s.save(&format!("{dir}/mood-{level:.0}.png"));
    }
    all.save(&format!("{dir}/moods-shuffled.png"));
}

/// Fingers at its cheek, then the whole duck on them: every picture a twentieth of a second later, the real size and
/// larger. At the end: the face that mien.rs has for it, on a cheek that is pulled ever further.
fn pulls(out: &str) {
    let cheek = Vec3::new(0.52, 1.08, 0.33);
    let (w, real, big, whole, mien) = (1920, 236, 268, 330, 216);
    let mut s = Studio::new(w as usize, (3 * 16 + real + 2 * (big + whole + mien)) as usize, LIGHT);
    // `cols`: how many cells in a row, `n` in all; `h`: how high one is; `pin`: where in it the fingers took hold, and
    // whether it goes along with them; `path`: seconds and where the fingers are by then, in duck units from there.
    let film = |s: &mut Sheet, top: i32, [cols, n]: [i32; 2], h: i32, zoom: f32, (pin, along): ([i32; 2], bool), gap: usize, path: &[(f32, Vec2)]| {
        let mut p = Play::new(1.0, 800.0);
        p.pet.areas = vec![Area { x: 0.0, y: 0.0, w: 4000.0, h: 3000.0, scale: zoom }];
        p.pet.spot = Vec2::new(2000.0, 2000.0);
        p.pet.home = p.pet.spot;
        p.pet.come_home();
        p.run(0.2);
        let (from, unit) = (p.pet.where_is(cheek), p.pet.unit());
        p.pet.pointer(Pointer::Move(from));
        p.pet.pointer(Pointer::Down(from));
        let cw = w / cols;
        for f in 0..n as usize * gap {
            let t = f as f32 / 60.0;
            let i = path.iter().position(|q| q.0 > t).unwrap_or(path.len() - 1).max(1);
            let (a, b) = (path[i - 1], path[i]);
            let o = a.1.lerp(b.1, ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0));
            let at = from + Vec2::new(o.x, -o.y) * unit;
            p.pet.pointer(Pointer::Move(at));
            p.step();
            if f % gap == gap - 1 {
                let i = (f / gap) as i32;
                let (x, y) = (i % cols * cw, top + i / cols * h);
                let eye = if along { at } else { from };
                let fr = p.pet.frame();
                let (dx, dy) = (x + pin[0] + fr.x - eye.x as i32, y + pin[1] + fr.y - eye.y as i32);
                s.lay(fr.body, dx, dy, [x, y, x + cw - 2, y + h - 2]);
            }
        }
    };
    let away = [(0.0, Vec2::ZERO), (0.45, Vec2::new(0.62, 0.08)), (0.6, Vec2::new(0.64, 0.08))];
    let lift = [(0.0, Vec2::ZERO), (0.4, Vec2::new(0.8, 0.5)), (0.9, Vec2::new(1.2, 1.2)), (1.4, Vec2::new(0.2, 1.4)), (2.0, Vec2::new(-0.6, 1.2))];
    label(&mut s.s, 4, 3, "HELD BY THE CHEEK");
    film(&mut s.s, 16, [8, 8], real, 1.0, ([146, 118], false), 5, &away);
    film(&mut s.s, 16 + real, [5, 10], big, 1.8, ([250, 176], false), 4, &away);
    let y = 16 + real + 2 * big;
    label(&mut s.s, 4, y as usize + 3, "LIFTED BY THE CHEEK");
    film(&mut s.s, y + 16, [6, 12], whole, 1.0, ([212, 84], true), 10, &lift);
    let y = y + 16 + 2 * whole;
    label(&mut s.s, 4, y as usize + 3, "MIEN--PULLED");
    for i in 0..12 {
        let k = i as f32 / 11.0;
        let mut p = Pose::default();
        mien::pulled(k).put(&mut p);
        let mut soft = Soft::default();
        soft.grab(Region::CheekL, cheek, Vec3::new(0.80, 0.0, 0.60));
        for _ in 0..60 {
            soft.step(1.0 / 60.0, &Rig::anchors(&p), Vec3::ZERO);
            soft.held().unwrap().pull.x = Vec3::new(0.40, 0.04, -0.04) * k;
        }
        let cw = w / 6;
        s.bent(&p, &soft, Vec3::new(0.22, 1.24, 0.5), 150.0, [i % 6 * cw, y + 16 + i / 6 * mien, cw - 2, mien - 2]);
    }
    s.s.save(out);
}

/// Flesh drawn as far as it goes, eight ways, from five spots; the eyes stay wide open, to see what becomes of them.
fn tugs(out: &str, zoom: f32) {
    let (cw, ch) = ((150.0 * zoom) as i32, (130.0 * zoom) as i32);
    let spots = [
        (Region::CheekL, Vec3::new(0.52, 1.08, 0.33), Vec3::new(0.80, 0.0, 0.60)),
        (Region::CheekL, Vec3::new(0.42, 1.27, 0.46), Vec3::new(0.55, 0.15, 0.80)),
        (Region::Head, Vec3::new(0.30, 1.52, 0.42), Vec3::new(0.40, 0.55, 0.72)),
        (Region::Beak, Vec3::new(0.20, 1.12, 0.80), Vec3::new(0.30, 0.0, 0.95)),
        (Region::CheekR, Vec3::new(-0.52, 1.08, 0.33), Vec3::new(-0.80, 0.0, 0.60)),
    ];
    let mut s = Studio::new((8 * cw) as usize, spots.len() * ch as usize, LIGHT);
    for (j, (region, at, normal)) in spots.into_iter().enumerate() {
        for i in 0..8 {
            let (y, x) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            let mut p = face(Face { eye: [Eye { upper: 1.12, lower: 1.06, size: 1.12, ..Eye::OPEN }; 2], brow: 0.8, worry: 0.8, smile: -0.4, ..Face::CALM });
            let mut soft = Soft::default();
            soft.grab(region, at, normal.normalize());
            for _ in 0..40 {
                soft.sway(&mut p.clone(), 1.0 / 60.0);
                soft.step(1.0 / 60.0, &Rig::anchors(&p), Vec3::ZERO);
                soft.held().unwrap().pull.x = Vec3::new(x, y, 0.25) * gaga_core::soft::flesh(region).reach;
            }
            soft.sway(&mut p, 1.0 / 60.0);
            s.bent(&p, &soft, Vec3::new(0.06, 1.24, 0.4), 100.0 * zoom, [i * cw, j as i32 * ch, cw - 2, ch - 2]);
        }
    }
    s.s.save(out);
}

/// In somebody's fingers: both cheeks, belly, head, beak, wing, foot, and up in the air. The real size, and its head larger.
fn held(out: &str) {
    // Where they take hold; where they go, up is +, and within how many seconds; the moment that is shown.
    let all: [([f32; 3], [f32; 2], f32, f32); 8] = [
        ([-0.52, 1.08, 0.33], [-0.34, 0.04], 0.35, 0.80), ([0.52, 1.08, 0.33], [0.72, 0.10], 0.50, 0.95), ([0.10, 0.45, 0.55], [0.18, -0.08], 0.30, 0.70),
        ([0.05, 1.80, 0.20], [0.04, 0.30], 0.35, 0.80), ([0.0, 1.15, 0.88], [0.08, 0.0], 0.20, 0.60), ([0.80, 0.50, 0.05], [0.36, 0.12], 0.30, 0.70),
        ([0.25, 0.10, 0.25], [0.20, -0.06], 0.25, 0.70), ([0.05, 1.80, 0.20], [0.10, 1.25], 0.50, 1.95),
    ];
    let (w, small, big) = (300, 280, 310);
    let mut s = Sheet::new(w as usize * all.len(), (small + big) as usize, LIGHT);
    for (i, (at, to, by, t)) in all.into_iter().enumerate() {
        for (y, h, zoom, middle) in [(0, small, 1.0, Vec3::new(0.0, 0.93, 0.0)), (small, big, 1.6, MIDDLE)] {
            let mut p = Play::new(zoom, 800.0);
            p.pet.settings.talk = false;
            let (from, unit) = (p.pet.where_is(at.into()), p.pet.unit());
            p.pet.pointer(Pointer::Move(from));
            p.pet.pointer(Pointer::Down(from));
            for f in 1..=(t * 60.0) as usize {
                p.pet.pointer(Pointer::Move(from + Vec2::new(to[0], -to[1]) * (unit * smooth(0.0, by, f as f32 / 60.0))));
                p.step();
            }
            let (x, eye) = (i as i32 * w, p.pet.where_is(middle));
            let f = p.pet.frame();
            s.lay(f.body, x + w / 2 + f.x - eye.x as i32, y + h / 2 + f.y - eye.y as i32, [x, y, x + w, y + h]);
        }
    }
    s.save(out);
}

pub fn main(a: &[String]) {
    let what = a.first().map(String::as_str).unwrap_or("");
    let out = a.get(1).cloned().unwrap_or(format!("shots/face/{what}.png"));
    match what {
        "lids" => lids(&out),
        "beaks" => beaks(&out),
        "miens" => miens(&out, a.get(2).and_then(|u| u.parse().ok()).unwrap_or(100.0)),
        "gaze" => gaze(&out),
        "close" => close(&out),
        "mixes" => mixes(&out),
        "pull" => pulls(&out),
        "tugs" => tugs(&out, a.get(2).and_then(|u| u.parse().ok()).unwrap_or(1.0)),
        "moods" => moods(&out),
        "turns" => turns(&out),
        "blind" => blind(a.get(1).map_or("shots/blind", String::as_str)),
        "held" => held(&out),
        "speed" => speed(),
        _ => println!("studio face lids | miens | mixes | gaze | turns | pull | tugs | moods | beaks | close   [OUT.png]     studio face blind [DIR]     studio face held [OUT.png]     studio face speed"),
    }
}
