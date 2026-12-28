//! Contact sheets for whoever works on how the duck looks.
//!
//!   studio pose [unit=100] [cell=230x250] [cols=8] [bg=e2e8ee] [out=shots/pose.png] CELL...
//!                                  one picture per CELL, which says what differs from standing still, as in
//!                                  yaw:0.6,nod:-0.3,raise:1.6 (see `scene` below for all the words)
//!   studio look [DIR]              the sheets that show whether it is beautiful from everywhere, into shots/look
//!   studio edge                    how well its outline stands out against a white window
use crate::Sheet;
use gaga_core::canvas::Canvas;
use gaga_core::face::{Eye, Face};
use gaga_core::glam::Vec3;
use gaga_core::mien;
use gaga_core::mood::Mood;
use gaga_core::pose::Pose;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Region, Rig, TILT};
use gaga_core::soft::Soft;
use gaga_core::util::Now;

/// A pose, how light the room is, how pale the duck, and what pulls at its flesh.
struct Scene {
    pose: Pose,
    day: f32,
    pale: f32,
    soft: Soft,
}

/// From words like `yaw:0.6,nod:-0.3`.
fn scene(words: &str) -> Scene {
    let mut p = Pose::default();
    let (mut day, mut pale, mut soft, mut pull) = (1.0, 0.0, Soft::default(), None);
    for w in words.split(',').filter(|w| !w.is_empty()) {
        let (k, v) = w.split_once(':').unwrap_or((w, "1"));
        let v: f32 = v.parse().unwrap_or(0.0);
        match k {
            "yaw" => p.yaw = v,
            "pitch" => p.pitch = v,
            "roll" => (p.roll, p.pivot) = (v, 0.9),
            "squash" => p.squash = v,
            "nod" => p.head.x = v,
            "turn" => p.head.y = v,
            "tilt" => p.head.z = v,
            "leanx" => p.lean.x = v,
            "leany" => p.lean.y = v,
            "lean" => p.lean.z = v,
            "hips" => p.hips.x = v,
            "craney" => p.crane.y = v,
            "raise" => p.wing.iter_mut().for_each(|w| w.raise = v),
            "raise0" => p.wing[0].raise = v,
            "swing" => p.wing.iter_mut().for_each(|w| w.swing = v),
            "lift" => p.foot[0].at.y = v,
            "lift1" => p.foot[1].at.y = v,
            "step" => p.foot[0].at.z = v,
            "step1" => p.foot[1].at.z = v,
            "toes" => p.foot[0].pitch = v,
            "toes1" => p.foot[1].pitch = v,
            "out" => p.foot[0].yaw = v,
            "beak" => p.beak = v,
            "breath" => p.breath = v,
            "tuftx" => p.tuft.x = v,
            "tufty" => p.tuft.y = v,
            "full" => p.belly = v,
            "tail" => p.tail.x = v,
            "tailup" => p.tail.y = v,
            "smile" => p.face.smile = v,
            "blush" => p.face.blush = v,
            "happy" => p.face = Face { smile: 1.0, blush: 1.0, ..Face::both(Eye::HAPPY) },
            "sad" => mien::SAD.put(&mut p),
            "sleepy" => mien::SLEEPY.put(&mut p),
            "asleep" => p.face.eye = [Eye::ASLEEP; 2],
            "day" => day = v,
            "pale" => pale = v,
            // As it stands there when its mood is so high.
            "mood" => {
                let mut m = Mood::new(Now::default());
                m.set(v);
                m.off(0.0, Now::default());
                m.wear(&mut p);
                pale = m.pale();
            }
            // Something between two fingers, pulled out this far.
            "cheek" => pull = Some((Region::CheekL, Vec3::new(0.68, 1.08, 0.22), Vec3::new(0.95, 0.0, 0.3), Vec3::X * v)),
            "belly" => pull = Some((Region::Belly, Vec3::new(0.10, 0.46, 0.60), Vec3::Z, Vec3::new(0.7, 0.0, 0.7) * v)),
            "butt" => pull = Some((Region::Butt, Vec3::new(0.0, 0.40, -0.78), Vec3::NEG_Z, Vec3::NEG_Z * v)),
            _ => println!("no word called {k:?}"),
        }
    }
    if let Some((region, at, out, way)) = pull {
        soft.grab(region, at, out);
        for _ in 0..40 {
            if let Some(q) = soft.held() {
                q.pull.x = way;
            }
            soft.sway(&mut p.clone(), 1.0 / 60.0);
            soft.step(1.0 / 60.0, &Rig::anchors(&p), Vec3::ZERO);
        }
        soft.sway(&mut p, 1e-4);
    }
    Scene { pose: p, day, pale, soft }
}

/// Grounds as people have them. `unit`: pixels per duck unit.
fn ground(kind: usize, x: usize, y: usize) -> [u8; 3] {
    let (u, v) = (x as f32, y as f32);
    match kind {
        0 => [255; 3],
        1 => [240, 240, 240],
        2 => [28, 30, 36],
        3 => [16, 82, 150],
        4 => [246, 205, 96],
        _ => {
            // Meadow flowers, out of focus.
            let mut c = [96.0 + 34.0 * (v * 0.012).cos(), 142.0 + 26.0 * (u * 0.017).sin(), 92.0 + 20.0 * (v * 0.02).sin()];
            for i in 0..46 {
                let r = |k: f32| ((i as f32 + 1.0) * k).sin() * 43758.547;
                let (cx, cy, s) = (r(12.99).rem_euclid(1.0) * 560.0, r(78.23).rem_euclid(1.0) * 300.0, 9.0 + r(3.7).rem_euclid(1.0) * 20.0);
                let (dx, dy) = ((u.rem_euclid(560.0) - cx) / s, (v.rem_euclid(300.0) - cy) / s);
                let a = (1.25 - (dx * dx + dy * dy).sqrt() * (1.0 + 0.18 * (dy.atan2(dx) * 5.0).cos())).clamp(0.0, 1.0) * 0.85;
                let f = [[250.0, 236.0, 246.0], [246.0, 158.0, 178.0], [255.0, 214.0, 90.0], [170.0, 140.0, 220.0]][i % 4];
                for k in 0..3 {
                    c[k] += (f[k] - c[k]) * a;
                }
            }
            c.map(|c| c.clamp(0.0, 255.0) as u8)
        }
    }
}

struct Desk {
    rig: Rig,
    unit: f32,
    w: usize,
    h: usize,
    /// How far above the lower edge of a cell the feet stand, in duck units.
    floor: f32,
}

impl Desk {
    fn new(unit: f32, w: usize, h: usize) -> Self {
        Desk { rig: Rig::new(), unit, w, h, floor: 0.28 }
    }
    fn shot(&mut self, words: &str) -> Canvas {
        let Scene { pose: p, day, pale, soft } = scene(words);
        let mut c = Canvas::new(self.w, self.h);
        let cam = Cam::new(self.w as f32 / 2.0, self.h as f32 - self.floor * self.unit, self.unit, TILT);
        self.rig.daylight = day;
        self.rig.pale = pale;
        self.rig.bend(&p, &soft, &cam);
        self.rig.draw(&mut Raster::new(self.w, self.h), &mut c.px, &p, true, self.unit);
        c
    }
    fn sheet(&mut self, cells: &[String], cols: usize, bg: [u8; 3]) -> Sheet {
        let mut s = Sheet::new(self.w * cols, self.h * cells.len().div_ceil(cols), bg);
        for (i, words) in cells.iter().enumerate() {
            let (x, y) = ((i % cols * self.w) as i32, (i / cols * self.h) as i32);
            s.lay(&self.shot(words), x, y, [x, y, x + self.w as i32, y + self.h as i32]);
        }
        s
    }
}

fn hex(c: &str) -> [u8; 3] {
    let v = u32::from_str_radix(c, 16).unwrap_or(0xe2e8ee);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub fn poses(args: &[String]) {
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let cell = get("cell", "230x250");
    let (w, h) = cell.split_once('x').expect("cell=WIDTHxHEIGHT");
    let mut d = Desk::new(get("unit", "100").parse().unwrap(), w.parse().unwrap(), h.parse().unwrap());
    let cells: Vec<String> = args.iter().filter(|a| !a.contains('=')).cloned().collect();
    let cols = get("cols", "8").parse::<usize>().unwrap().min(cells.len());
    d.sheet(&cells, cols, hex(&get("bg", "e2e8ee"))).save(&get("out", "shots/pose.png"));
}

/// The real size, on what people have on their desktops.
fn white(path: &str) {
    const POSES: [&str; 6] = ["", "yaw:-0.62", "yaw:1.5", "yaw:2.7", "happy,beak:0.9,raise:1.6", "tilt:0.2,turn:0.4,nod:0.1"];
    let mut d = Desk::new(100.0, 216, 246);
    let mut s = Sheet::new(d.w * POSES.len(), d.h * 6, [255; 3]);
    for k in 0..6 {
        for (y, x) in (0..d.h).flat_map(|y| (0..d.w * POSES.len()).map(move |x| (y, x))) {
            s.px[(k * d.h + y) * s.w + x] = ground(k, x, y);
        }
        for (i, words) in POSES.iter().enumerate() {
            let (x, y) = ((i * d.w) as i32, (k * d.h) as i32);
            s.lay(&d.shot(words), x, y, [x, y, x + d.w as i32, y + d.h as i32]);
        }
    }
    s.save(path);
}

/// The head turned every way it may be turned: nodding from row to row, turning from column to column, for three tilts.
fn heads(path: &str) {
    let mut cells = Vec::new();
    for nod in [0.6, 0.3, 0.0, -0.3, -0.6] {
        for tilt in [-0.4, 0.0, 0.4] {
            for turn in [-0.9, -0.45, 0.0, 0.45, 0.9] {
                cells.push(format!("nod:{nod},turn:{turn},tilt:{tilt}"));
            }
        }
    }
    Desk::new(82.0, 190, 206).sheet(&cells, 15, hex("e2e8ee")).save(path);
}

fn all(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

pub fn look(dir: &str) {
    white(&format!("{dir}/white.png"));
    heads(&format!("{dir}/heads.png"));
    let sides: Vec<String> = [0.35, 0.62, 0.95, 1.25, 1.57, 1.9, 2.2, 2.5, 2.8, 3.14, -2.7, -2.2, -1.57, -1.0].iter().map(|y| format!("yaw:{y}")).collect();
    Desk::new(170.0, 380, 416).sheet(&sides, 7, hex("eeeae4")).save(&format!("{dir}/back-side.png"));
    let wings = all(&[
        "", "raise:0.4", "raise:0.8", "raise:1.2", "raise:1.6", "raise:1.8,swing:0.3", "raise:2.2", "raise:2.6", "raise:-0.3,swing:2.3",
        "yaw:-0.62", "yaw:-0.62,raise:1.6", "yaw:0.95,raise:1.2", "yaw:1.57", "yaw:1.57,raise:1.6", "yaw:2.6", "yaw:2.6,raise:1.6", "yaw:-0.95,raise0:0.8,swing:-1.35",
        "happy,beak:1,raise:1.6",
    ]);
    Desk::new(150.0, 400, 370).sheet(&wings, 6, hex("eeeae4")).save(&format!("{dir}/wings.png"));
    let feet = all(&[
        "lift:0.05,toes:-0.2", "lift:0.1,toes:0.5", "lift:0.17,toes:-0.3,hips:-0.13,lean:0.15", "lift:0.17,toes:0.5,hips:-0.13,lean:0.15", "toes:0.65", "step:-0.17,step1:-0.17,squash:0.9",
        "yaw:0.98,lift:0.1,step:0.12", "yaw:0.98,step:0.15,step1:-0.15,toes1:-0.5,lift1:0.1", "yaw:-0.95,lift:0.05,step:-0.27,toes:-0.8", "yaw:1.57,lift:0.1,toes:0.3",
        "lift:-0.03,lift1:-0.03,toes:-0.8,toes1:0.1,step:-0.1,step1:0.1,squash:1.15", "yaw:0.6,lift:-0.03,lift1:-0.03,toes:-0.8,toes1:0.1,step:-0.1,step1:0.1,squash:1.3",
        "yaw:2.6,lift:0.1", "yaw:2.6",
    ]);
    Desk::new(150.0, 380, 360).sheet(&feet, 7, hex("eeeae4")).save(&format!("{dir}/feet.png"));
}

/// CIE L*a*b* of a screen colour.
fn lab(c: [f32; 3]) -> [f32; 3] {
    let l = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let x = f((0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2]) / 0.9505);
    let y = f(0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]);
    let z = f((0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2]) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// Contrast to white, as the web's rules for readable text count it.
fn contrast(c: [f32; 3]) -> f32 {
    let l = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    1.05 / (0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2] + 0.05)
}

/// All along the outline: the pixel that differs most from white, within two pixels of where the duck ends. In the last
/// columns the contrast to white on the side away from the window, right and below.
pub fn edge() {
    println!("difference to pure white (CIE 1976) along the outline; where: duck units");
    println!("  %  pose                         least   a 20th   middle   where the least is    far side: a 20th, middle");
    for unit in [100.0, 74.0, 150.0] {
        let mut d = Desk::new(unit, (unit * 3.0) as usize, (unit * 3.7) as usize);
        for words in ["", "yaw:0.62", "yaw:-0.62", "yaw:1.57", "yaw:-1.57", "yaw:2.6", "yaw:3.14", "happy,raise:1.6", "tilt:0.3", "squash:0.7", "squash:1.4"] {
            let c = d.shot(words);
            let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= c.w as i32 || y >= c.h as i32 { [0; 4] } else { c.px[y as usize * c.w + x as usize] };
            let on = |p: [u8; 4]| [0, 1, 2].map(|k| (p[k] as f32 + 255.0 - p[3] as f32) / 255.0);
            let differs = |p: [u8; 4]| {
                let [l, a, b] = lab(on(p));
                ((l - 100.0).powi(2) + a * a + b * b).sqrt()
            };
            let (mut all, mut far) = (Vec::new(), Vec::new());
            for (y, x) in (0..c.h as i32).flat_map(|y| (0..c.w as i32).map(move |x| (y, x))) {
                let rim = at(x, y)[3] >= 128 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| at(x + d.0, y + d.1)[3] < 128);
                if rim {
                    let most = (-2..=2).flat_map(|j| (-2..=2).map(move |i| (i, j))).filter(|(i, j)| i * i + j * j <= 5).map(|(i, j)| differs(at(x + i, y + j))).fold(0.0, f32::max);
                    all.push((most, x, y));
                    // Which way is out, from how the duck covers the pixels around.
                    let slope = |dx: i32, dy: i32| (-3..=3).map(|k| at(x - 2 * dx + k * dy, y - 2 * dy + k * dx)[3] as f32 - at(x + 2 * dx + k * dy, y + 2 * dy + k * dx)[3] as f32).sum::<f32>();
                    let (right, down) = (slope(1, 0), slope(0, 1));
                    if (right * 0.57 + down * 0.82) > 0.5 * right.hypot(down) {
                        far.push((-2..=2).flat_map(|j| (-2..=2).map(move |i| (i, j))).filter(|(i, j)| i * i + j * j <= 5).map(|(i, j)| contrast(on(at(x + i, y + j)))).fold(0.0, f32::max));
                    }
                }
            }
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            far.sort_by(f32::total_cmp);
            let (least, x, y) = all[0];
            println!("{:3.0} {words:28} {least:7.1} {:8.1} {:8.1}   {:5.2} {:5.2}   {:18.2} {:8.2}", unit, all[all.len() / 20].0, all[all.len() / 2].0, (x as f32 - c.w as f32 / 2.0) / unit, (c.h as f32 - d.floor * unit - y as f32) / unit, far[far.len() / 20], far[far.len() / 2]);
        }
    }
}

/// How wide the bare duck is seen from the front, at every height: does it have a neck?
pub fn widths() {
    let mut d = Desk::new(200.0, 640, 560);
    let c = d.shot("raise:-0.6");
    for y in (0..c.h).step_by(10) {
        let row = &c.px[y * c.w..][..c.w];
        let (Some(a), Some(b)) = (row.iter().position(|p| p[3] > 127), row.iter().rposition(|p| p[3] > 127)) else { continue };
        println!("{:.2} {:.3}", (c.h as f32 - d.floor * 200.0 - y as f32) / 200.0, (b - a + 1) as f32 / 400.0);
    }
}
