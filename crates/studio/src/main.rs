//! The headless studio: draws GAGA without any window. For looking at it, and for measuring.
//!
//!   studio looks [OUT.png]            the duck from all sides, with all faces
//!   studio hero [OUT.png]             four big portraits, and the real size on dark, light and busy ground
//!   studio dress [OUT.png] [0..7]     what it can wear, from all sides
//!   studio film NAME [OUT.png] [zoom=1] [every=3] [cells=32] [mood=70]
//!                                     fingers on it, as a strip of moments (`studio film` lists the scenes)
//!   studio pulls [cheek|belly|...]    how flesh looks that is held so many pixels from its place (see pulls.rs)
//!   studio act NAME [with=X] [secs=8] [every=0.25] [cols=8] [cell=300] [hour=15] [mood=70] [size=1] [zoom=1] [bg=e2e8ee]
//!              [tap=T:X,Y]... [drag=T:X,Y>T:X,Y>...]... [key=T]... [out=shots/act-NAME.png] [frames=DIR]
//!              [do=T:WHAT]... from the menu: call write0..4 snack lamp home hide, or a number; [point=T:X,Y]... hovers
//!              [over=T:WHAT]... the menu is open, and this line of it is marked (0: none; shut: it is closed again)
//!              [belly=T:SIDE:WORDS]... its belly says that, on this side of it (1 right, -1 left, 0 before its feet)
//!              [trip=GONE,TOTAL] away since GONE of TOTAL seconds; [trips=1] which trip it is; [rush=1] so many times
//!              as fast runs the clock on the wall; [at=0.5,0.667] where on the screen it stands
//!              [move=T:X,Y>T:X,Y>...]... the pointer goes there without a press (it is drawn, too)
//!              [spot=800,600] [screen=1600,900] [beside=W,H] where it stands on what screen (pixels), and a second screen
//!                                     on the right of it; what is off the screens is dark (xray=1: seen through)
//!              [follow=1] [wide=CELL] [from=0]  the camera goes along, with a ruler that is nailed to the desktop;
//!                                     cells of another width; the second at which the strip begins
//!              [quiet=0] [typing=1] [seed=7]  so many seconds nobody has touched the computer; somebody is typing; other dice
//!              [date=12-31]  what belongs to that day is there (see acts/year.rs), and it has been living here for weeks
//!              [berth=1]  they have pulled its bed elsewhere before: it comes down right where it lives, and not beside it
//!              [fed=0] [ago=0] [born=SECS]  it has had so many meals, so many seconds ago; its birth tells what it likes best
//!              [did=gym:3,120,2]... [mark=gym]  they have done that together three times, got so far, on two days; that is left on it of it
//!              [grow="grow.young 1;grow.up 3;own 5;set 5"]  how far it has come, in lines of its file (core/src/save.rs)
//!              [mouth=bargains]  it does what they have chosen, but says that it will not (feet, will not)
//!              [steps=FILE]           60 times a second: time, spot x y, right foot x y, left foot x y (pixels), yaw
//!                                     any act by its name, as a strip; presses are on the stage (duck units, y up)
//!   studio game NAME ...              wide scenes and games (see game.rs)
//!   studio flat [only=all|words|numbers|bits|bubbles|ducks|edges|games|keys|papers|time] [scale=1,1.5,2]
//!               [on=0,1,2,3,4] [crop=X,Y,W,H] [zoom=1] [out=shots/flat.png]
//!                                     letters, bubbles, hearts and so on at three scales, on (on=) white, light grey,
//!                                     dark, blue and flowers; only=time measures them
//!   studio sounds [DIR]               four takes of every sound as DIR/NAME-TAKE.wav, DIR/sounds.png to look at them, and
//!                                     DIR/hand-*.wav: pinches, a long pull, up the scale, three moods, as a hand would
//!                                     do it; DIR/hoarse.wav: made to quack without end
//!   studio signs [DIR]                everything it can hold up: at its real size, and as people can copy it
//!   studio ages [DIR]                 how it grows up, for the page (see ages.rs)
//!   studio bench                      milliseconds per picture
//!   studio face lids|miens|mixes|gaze|pull|blind ...                 every degree of the lids, every mien, ... (faces.rs)
//!   studio rest | memory | same       what a duck costs that nobody plays with (see rest.rs)
//!   studio bed [with=asleep] [zoom=2.5] [hour=14] [t=4.9] [bg=e2e8ee] [out=...]   the bed, one picture
//!   studio bed all [DIR] | bed bench  the sheets to judge it by; what it costs next to the duck alone
//!   studio shots DIR, studio diff OLD NEW     has the renderer changed the picture? (see compare.rs)
mod ages;
mod clock;
#[path = "../../core/tests/common/heap.rs"]
mod heap;
mod compare;
mod faces;

use gaga_core::canvas::Canvas;
use gaga_core::face::{Eye, Face};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::look;
use gaga_core::memory::Memory;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::pose::*;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Region, Rig, TILT};
use gaga_core::soft::Soft;
use gaga_core::synth::{self, Cue, Ring, Sound, Throat};
use gaga_core::util::{Now, Rng};
use std::time::Instant;

mod flat;
mod game;
mod pulls;
mod rest;
mod sheets;
mod signs;

#[global_allocator]
static HEAP: heap::Heap = heap::Heap;

/// What lies behind a scene: one colour (`bg=e2e8ee`), or a picture that stands still while the duck moves, as somebody's
/// desktop does (`bg=FILE.png`; `bg=page`, `bg=code`, `bg=photo` are those in tools/walls: a white page full of words, dark
/// code, and a colourful photograph).
struct Wall {
    w: i32,
    h: i32,
    px: Vec<[u8; 3]>,
}

impl Wall {
    fn new(what: &str) -> Self {
        let file = match what {
            "page" | "code" | "photo" => format!("tools/walls/{what}.png"),
            w => w.to_string(),
        };
        if !file.ends_with(".png") {
            let c = u32::from_str_radix(&file, 16).unwrap_or(0xe2e8ee);
            return Wall { w: 1, h: 1, px: vec![[(c >> 16) as u8, (c >> 8) as u8, c as u8]] };
        }
        let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&file).unwrap_or_else(|e| panic!("{file}: {e}"))));
        d.set_transformations(png::Transformations::normalize_to_color8());
        let mut r = d.read_info().unwrap();
        let mut all = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut all).unwrap();
        let n = i.color_type.samples();
        let px = all[..i.buffer_size()].chunks_exact(n).map(|c| if n < 3 { [c[0]; 3] } else { [c[0], c[1], c[2]] }).collect();
        Wall { w: i.width as i32, h: i.height as i32, px }
    }
}

struct Sheet {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

impl Sheet {
    fn new(w: usize, h: usize, bg: [u8; 3]) -> Self {
        Sheet { w, h, px: vec![bg; w * h] }
    }
    /// Hangs the wall into `clip` (left, top, right, bottom); its upper left corner is at (x, y).
    fn paper(&mut self, wall: &Wall, x: i32, y: i32, clip: [i32; 4]) {
        for v in clip[1].max(0)..clip[3].min(self.h as i32) {
            for u in clip[0].max(0)..clip[2].min(self.w as i32) {
                self.px[v as usize * self.w + u as usize] = wall.px[((v - y).rem_euclid(wall.h) * wall.w + (u - x).rem_euclid(wall.w)) as usize];
            }
        }
    }
    /// Colours what lies in `clip` (left, top, right, bottom) by a rule for its pixels: the colour, and how much of it.
    fn tint(&mut self, clip: [i32; 4], f: impl Fn(i32, i32) -> Option<([u8; 3], f32)>) {
        for v in clip[1].max(0)..clip[3].min(self.h as i32) {
            for u in clip[0].max(0)..clip[2].min(self.w as i32) {
                if let Some((c, a)) = f(u, v) {
                    let d = &mut self.px[v as usize * self.w + u as usize];
                    for q in 0..3 {
                        d[q] = (d[q] as f32 + (c[q] as f32 - d[q] as f32) * a) as u8;
                    }
                }
            }
        }
    }
    fn lay(&mut self, c: &Canvas, x: i32, y: i32, clip: [i32; 4]) {
        for j in 0..c.h as i32 {
            for i in 0..c.w as i32 {
                let (u, v) = (x + i, y + j);
                if u < clip[0].max(0) || v < clip[1].max(0) || u >= clip[2].min(self.w as i32) || v >= clip[3].min(self.h as i32) {
                    continue;
                }
                let s = c.px[j as usize * c.w + i as usize];
                let d = &mut self.px[v as usize * self.w + u as usize];
                let k = 255 - s[3] as u32;
                for q in 0..3 {
                    d[q] = (s[q] as u32 + (d[q] as u32 * k + 127) / 255).min(255) as u8;
                }
            }
        }
    }
    fn save(&self, path: &str) {
        if let Some(d) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(self.px.as_flattened()).unwrap();
        println!("{path}  {}x{}", self.w, self.h);
    }
}

/// From all sides, with all faces.
fn poses() -> Vec<Pose> {
    let d = Pose::default;
    let face = |f: Face| Pose { face: f, ..Pose::default() };
    let turned = |yaw: f32| Pose { yaw, ..Pose::default() };
    let up = Wing { raise: 1.6, ..Default::default() };
    vec![
        d(), turned(0.6), turned(1.45), turned(2.6), turned(-0.9), Pose { head: Vec3::new(0.15, 0.4, 0.2), ..d() },
        Pose { beak: 1.0, wing: [up; 2], ..face(Face { smile: 1.0, blush: 1.0, ..Face::both(Eye::HAPPY) }) },
        face(Face::both(Eye::ASLEEP)), face(gaga_core::mien::SLEEPY.face),
        face(gaga_core::mien::SAD.face),
        Pose { beak: 0.4, ..face(Face::both(Eye::SQUEEZE)) }, face(Face::both(Eye::DIZZY)),
        face(Face::both(Eye::HEART)), Pose { squash: 0.8, ..d() }, Pose { squash: 1.15, ..d() },
        Pose { beak: 0.8, ..d() }, Pose { yaw: 0.7, beak: 0.9, ..d() }, Pose { foot: [Foot { at: Vec3::new(0.0, 0.1, 0.05), pitch: 0.5, yaw: 0.0 }, Foot::default()], ..d() },
    ]
}

fn looks(path: &str) {
    let mut rig = Rig::new();
    println!("{:?} corners, triangles", rig.counts());
    let poses = poses();
    let (cw, ch, unit) = (330usize, 330usize, 132.0);
    let cols = 6;
    let mut s = Sheet::new(cw * cols, ch * poses.len().div_ceil(cols), [226, 232, 238]);
    let mut r = Raster::new(cw, ch);
    for (i, p) in poses.iter().enumerate() {
        let mut c = Canvas::new(cw, ch);
        let cam = Cam::new(cw as f32 / 2.0, ch as f32 - 34.0, unit, TILT);
        rig.bend(p, &Soft::default(), &cam);
        rig.draw(&mut r, &mut c.px, p, true, unit);
        let (x, y) = ((i % cols * cw) as i32, (i / cols * ch) as i32);
        s.lay(&c, x, y, [x, y, x + cw as i32, y + ch as i32]);
    }
    s.save(path);
}

/// What people can dress it up in, from all sides. `only`: just this one.
fn dressed(path: &str, only: Option<usize>) {
    use gaga_core::props::dress::{draw, Sits};
    let mut rig = Rig::new();
    let poses = [
        Pose::default(), Pose { yaw: 0.6, ..Pose::default() }, Pose { yaw: -1.0, ..Pose::default() }, Pose { yaw: 1.57, ..Pose::default() },
        Pose { yaw: 2.7, ..Pose::default() }, Pose { squash: 0.72, ..Pose::default() }, Pose { head: Vec3::new(-0.35, 0.4, 0.25), ..Pose::default() },
    ];
    let all: Vec<usize> = (0..gaga_core::dress::THINGS.len()).filter(|k| only.is_none_or(|o| o == *k)).collect();
    let (cw, ch, unit) = if only.is_some() { (560usize, 620usize, 240.0) } else { (300, 320, 125.0) };
    let mut s = Sheet::new(cw * poses.len(), ch * all.len(), [226, 232, 238]);
    let mut r = Raster::new(cw, ch);
    for (j, k) in all.into_iter().enumerate() {
        for (i, p) in poses.iter().enumerate() {
            let mut c = Canvas::new(cw, ch);
            let cam = Cam::new(cw as f32 / 2.0, ch as f32 - 0.2 * unit, unit, TILT);
            rig.bend(p, &Soft::default(), &cam);
            rig.pin(p, &Soft::default());
            draw(&mut rig, &cam, k, &Sits { on: 1.0, by: Vec3::ZERO, spin: 0.0, swing: Vec2::ZERO });
            rig.draw(&mut r, &mut c.px, p, true, unit);
            let (x, y) = ((i * cw) as i32, (j * ch) as i32);
            s.lay(&c, x, y, [x, y, x + cw as i32, y + ch as i32]);
        }
    }
    s.save(path);
}

fn hero(path: &str) {
    let mut rig = Rig::new();
    let (cw, ch) = (620usize, 660usize);
    let mut s = Sheet::new(cw * 4, ch + 292, [238, 234, 228]);
    let mut paint = |s: &mut Sheet, p: &Pose, x: i32, y: i32, w: usize, h: usize, unit: f32| {
        let mut r = Raster::new(w, h);
        let mut c = Canvas::new(w, h);
        let cam = Cam::new(w as f32 / 2.0, h as f32 - 0.28 * unit, unit, TILT);
        rig.bend(p, &Soft::default(), &cam);
        rig.draw(&mut r, &mut c.px, p, true, unit);
        s.lay(&c, x, y, [x, y, x + w as i32, y + h as i32]);
    };
    for (i, yaw) in [0.0, 0.62, 1.5, 2.7].into_iter().enumerate() {
        paint(&mut s, &Pose { yaw, ..Pose::default() }, (i * cw) as i32, 0, cw, ch, 270.0);
    }
    // The real size (100% and 150%) on grounds as people have them.
    for y in ch..ch + 292 {
        for x in 0..cw * 4 {
            let k = x / (cw * 4 / 6);
            let (u, v) = (x as f32, y as f32);
            s.px[y * cw * 4 + x] = match k {
                0 => [28, 30, 36],
                1 => [250, 250, 250],
                2 => [(90.0 + 60.0 * (u * 0.02).sin()) as u8, (130.0 + 50.0 * (v * 0.03).sin()) as u8, 170],
                3 => [246, 205, 96],
                4 => [16, 82, 150],
                _ => [if (x / 9 + y / 14) % 3 == 0 { 205 } else { 252 }; 3],
            };
        }
    }
    for k in 0..6 {
        let x = (k * (cw * 4 / 6)) as i32;
        paint(&mut s, &Pose::default(), x, ch as i32 + 32, 190, 255, 100.0);
        paint(&mut s, &Pose { yaw: -0.5, ..Pose::default() }, x + 178, ch as i32, 230, 288, 118.0);
    }
    s.save(path);
}

/// A stage to play on: 60 steps a second, a clock that stands at three in the afternoon.
struct Play {
    pet: Pet,
    t: f32,
    now: Now,
    /// So many times as fast as the body runs the clock on the wall.
    rush: f32,
}

impl Play {
    fn new(zoom: f32, x: f32) -> Self {
        let now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut pet = Pet::new(7, now);
        pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0 * zoom, h: 900.0 * zoom, scale: zoom }];
        pet.spot = Vec2::new(x, 600.0) * zoom;
        pet.come_home();
        let mut p = Play { pet, t: 0.0, now, rush: 1.0 };
        p.run(0.5);
        p
    }
    /// The clock on the wall.
    fn time(&self) -> Now {
        let gone = (self.t * self.rush) as f64;
        Now { unix: self.now.unix + gone, ..self.now.later((gone / 60.0).floor() * 60.0) }
    }
    fn step(&mut self) {
        self.t += 1.0 / 60.0;
        self.pet.tick(1.0 / 60.0, self.time());
        self.pet.frame();
        for c in self.pet.cues() {
            println!("  {:.2}s {:?} pitch {:.2} gain {:.2} pull {:.2}", self.t - 0.5, c.sound, c.pitch, c.gain, c.pull);
        }
    }
    fn run(&mut self, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            self.step();
        }
    }
}

/// A hand on the duck: where it takes hold, its way (seconds and offsets, duck units, y up; at the last one it lets
/// go), how much room a cell needs around it (pixels), and where it stands on a screen of 1600.
struct Scene {
    name: &'static str,
    at: Vec3,
    path: Vec<(f32, f32, f32)>,
    half: i32,
    x: f32,
}

fn scenes() -> Vec<Scene> {
    let s = |name, at: [f32; 3], path: &[(f32, f32, f32)], half| Scene { name, at: at.into(), path: path.to_vec(), half, x: 800.0 };
    let tap = &[(0.0, 0.0, 0.0), (0.12, 0.0, 0.0)];
    // To and fro, then a moment of rest.
    let rub: Vec<(f32, f32, f32)> = (0..=60).map(|i| i as f32 / 20.0).map(|t| (t, (t * 11.0).sin() * 0.20, (t * 5.5).sin() * 0.05)).collect();
    vec![
        s("cheek", [0.52, 1.08, 0.33], &[(0.0, 0.0, 0.0), (0.4, 0.5, 0.05), (0.6, 0.55, 0.08)], 150),
        s("belly", [0.1, 0.45, 0.55], &[(0.0, 0.0, 0.0), (0.3, 0.3, -0.1), (0.5, 0.3, -0.1)], 150),
        s("wing", [0.80, 0.50, 0.05], tap, 150),
        s("beak", [0.0, 1.15, 0.88], tap, 150),
        s("foot", [0.25, 0.10, 0.25], &[(0.0, 0.0, 0.0), (0.25, 0.2, -0.1), (0.4, 0.2, -0.1)], 150),
        s("lift", [0.52, 1.08, 0.33], &[(0.0, 0.0, 0.0), (0.5, 0.9, 0.5), (1.0, 1.3, 1.2), (1.5, 0.2, 1.5), (2.0, -0.8, 1.2)], 260),
        s("poke", [0.45, 1.05, 0.42], tap, 150),
        s("tickle", [0.1, 0.45, 0.55], tap, 150),
        s("rub", [0.45, 1.05, 0.42], &rub, 150),
        s("rubhead", [0.05, 1.65, 0.40], &rub, 150),
        s("head", [0.05, 1.80, 0.20], &[(0.0, 0.0, 0.0), (0.3, 0.1, 0.5), (0.5, 0.1, 0.5)], 160),
        s("tuft", [0.07, 2.05, 0.08], &[(0.0, 0.0, 0.0), (0.3, 0.3, 0.3), (0.5, 0.3, 0.3)], 170),
        s("wingpull", [0.80, 0.50, 0.05], &[(0.0, 0.0, 0.0), (0.3, 0.45, 0.1), (0.5, 0.45, 0.1)], 160),
        s("beakpull", [0.0, 1.15, 0.88], &[(0.0, 0.0, 0.0), (0.3, 0.4, -0.1), (1.5, 0.4, -0.1)], 150),
        // Almost far enough: it trembles.
        s("warn", [0.52, 1.08, 0.33], &[(0.0, 0.0, 0.0), (0.4, 0.74, 0.1), (1.3, 0.76, 0.1)], 170),
        // Lifted, and kept up there for long.
        s("hang", [0.05, 1.80, 0.20], &[(0.0, 0.0, 0.0), (0.4, 0.1, 1.1), (7.0, 0.1, 1.1)], 260),
        s("hangcheek", [0.52, 1.08, 0.33], &[(0.0, 0.0, 0.0), (0.4, 0.3, 1.1), (7.0, 0.3, 1.1)], 260),
        s("hangbelly", [0.1, 0.45, 0.55], &[(0.0, 0.0, 0.0), (0.4, 0.3, 1.1), (7.0, 0.3, 1.1)], 260),
        s("hangbeak", [0.0, 1.13, 0.86], &[(0.0, 0.0, 0.0), (0.4, 0.3, 1.1), (7.0, 0.3, 1.1)], 260),
        s("liftfoot", [0.25, 0.10, 0.25], &[(0.0, 0.0, 0.0), (0.3, 0.1, 0.9), (1.4, 0.1, 2.9), (5.0, 0.1, 2.9)], 260),
        s("liftwing", [0.80, 0.50, 0.05], &[(0.0, 0.0, 0.0), (0.3, 0.4, 0.9), (1.4, -0.4, 2.2), (5.0, -0.4, 2.2)], 260),
        s("lifttuft", [0.07, 2.05, 0.08], &[(0.0, 0.0, 0.0), (0.3, 0.2, 1.0), (1.4, 0.2, 1.4), (5.0, 0.2, 1.4)], 280),
        // Thrown against the right edge of the screen; put down beside it.
        Scene { x: 1250.0, ..s("throw", [0.05, 1.80, 0.20], &[(0.0, 0.0, 0.0), (0.4, -0.6, 1.0), (0.7, -0.8, 1.0), (0.82, 1.2, 1.6)], 340) },
        Scene { x: 1350.0, ..s("ledge", [0.05, 1.80, 0.20], &[(0.0, 0.0, 0.0), (0.4, 0.3, 1.0), (1.2, 2.2, 0.6), (1.5, 2.2, 0.3)], 340) },
    ]
}

fn film(name: &str, args: &[String]) {
    let Some(q) = scenes().into_iter().find(|s| s.name == name) else {
        println!("films: {}", scenes().iter().map(|s| s.name).collect::<Vec<_>>().join(" "));
        return;
    };
    let get = |k: &str, d: f32| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).and_then(|v| v.parse().ok()).unwrap_or(d);
    let out = args.iter().find(|a| !a.contains('=')).cloned().unwrap_or(format!("shots/film-{name}.png"));
    let (zoom, every, cells) = (get("zoom", 1.0), get("every", if q.half > 200 { 6.0 } else { 3.0 }) as usize, get("cells", 32.0) as usize);
    let mut p = Play::new(zoom, q.x);
    p.pet.mood.set(get("mood", 70.0));
    let spot = p.pet.spot;
    let from = p.pet.where_is(q.at);
    let unit = p.pet.unit();
    p.pet.pointer(Pointer::Move(from));
    let start = p.t;
    p.pet.pointer(Pointer::Down(from));
    let cols = 8;
    let half = (q.half as f32 * zoom) as i32;
    let (cw, ch) = (half * 2, half * 2 + 20);
    let mut s = Sheet::new(cw as usize * cols, ch as usize * cells.div_ceil(cols), [226, 232, 238]);
    let mut down = true;
    for f in 0..cells * every {
        let t = p.t - start;
        if down {
            let i = q.path.iter().position(|q| q.0 > t);
            match i {
                Some(0) => {}
                Some(i) => {
                    let (a, b) = (q.path[i - 1], q.path[i]);
                    let k = (t - a.0) / (b.0 - a.0);
                    let o = Vec2::new(a.1 + (b.1 - a.1) * k, -(a.2 + (b.2 - a.2) * k)) * unit;
                    p.pet.pointer(Pointer::Move(from + o));
                }
                None => {
                    let e = q.path[q.path.len() - 1];
                    p.pet.pointer(Pointer::Up(from + Vec2::new(e.1, -e.2) * unit));
                    down = false;
                    println!("  {:.2}s let go", t);
                }
            }
        }
        p.step();
        if f % every == 0 {
            let i = f / every;
            let (x, y) = ((i % cols) as i32 * cw, (i / cols) as i32 * ch);
            let fr = p.pet.frame();
            // The desktop stands still: the cell shows the same piece of it all the time.
            let (dx, dy) = (x + cw / 2 - spot.x as i32 + fr.x, y + ch - (60.0 * zoom) as i32 - spot.y as i32 + fr.y);
            let clip = [x, y, x + cw - 2, y + ch - 2];
            s.lay(fr.body, dx, dy, clip);
            s.lay(fr.air, dx, dy, clip);
        }
    }
    println!("{name}: ends as {}", p.pet.doing());
    s.save(&out);
}

/// One event of a scripted hand: when, and what.
enum Do {
    Down(Vec2),
    Move(Vec2),
    Up(Vec2),
    Key,
    /// The pointer goes there without a button.
    Point(Vec2),
    /// Chosen from the menu.
    Choose(u32),
    /// Marked in the menu; None: that is shut again.
    Over(Option<u32>),
    /// Its belly says that, on this side.
    Belly(f32, String),
}

/// A line of the menu by a short name, or by its number.
fn choice(what: &str) -> u32 {
    use gaga_core::menu::id;
    match what {
        "call" => id::CALL,
        "snack" => id::SNACK,
        "lamp" => id::LAMP,
        "home" => id::RETURN,
        "hide" => id::HIDE,
        "eve" => id::EVE,
        w => match w.strip_prefix("write") {
            Some(n) => id::WRITE + n.parse::<u32>().unwrap_or(0),
            None => w.parse().unwrap_or(0),
        },
    }
}

fn act(args: &[String]) {
    let name = args.first().cloned().unwrap_or_default();
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let num = |k: &str, d: f32| get(k, &d.to_string()).parse::<f32>().unwrap_or(d);
    let (secs, every, cols, cell) = (num("secs", 8.0), num("every", 0.25), num("cols", 8.0) as usize, num("cell", 300.0) as i32);
    let wall = Wall::new(&get("bg", "e2e8ee"));
    let bg = wall.px[0];
    let point = |s: &str| {
        let (t, xy) = s.split_once(':').expect("T:X,Y");
        let (x, y) = xy.split_once(',').expect("T:X,Y");
        (t.parse::<f32>().unwrap(), Vec2::new(x.parse().unwrap(), y.parse().unwrap()))
    };
    let mut hand: Vec<(f32, Do)> = Vec::new();
    for s in args.iter().filter_map(|a| a.strip_prefix("move=")) {
        let p: Vec<(f32, Vec2)> = s.split('>').map(point).collect();
        hand.push((p[0].0, Do::Move(p[0].1)));
        for w in p.windows(2) {
            let n = ((w[1].0 - w[0].0) * 60.0).ceil().max(1.0);
            hand.extend((1..=n as usize).map(|i| (w[0].0 + (w[1].0 - w[0].0) * i as f32 / n, Do::Move(w[0].1.lerp(w[1].1, i as f32 / n)))));
        }
    }
    for a in args {
        if let Some(s) = a.strip_prefix("tap=") {
            let (t, p) = point(s);
            hand.push((t, Do::Down(p)));
            hand.push((t + 0.09, Do::Up(p)));
        } else if let Some(s) = a.strip_prefix("key=") {
            hand.push((s.parse().unwrap(), Do::Key));
        } else if let Some(s) = a.strip_prefix("point=") {
            let (t, p) = point(s);
            hand.push((t, Do::Point(p)));
        } else if let Some(s) = a.strip_prefix("do=") {
            let (t, what) = s.split_once(':').expect("T:WHAT");
            hand.push((t.parse().unwrap(), Do::Choose(choice(what))));
        } else if let Some(s) = a.strip_prefix("over=") {
            let (t, what) = s.split_once(':').expect("T:WHAT");
            hand.push((t.parse().unwrap(), Do::Over((what != "shut").then(|| choice(what)))));
        } else if let Some(s) = a.strip_prefix("belly=") {
            let v: Vec<&str> = s.splitn(3, ':').collect();
            hand.push((v[0].parse().unwrap(), Do::Belly(v[1].parse().unwrap(), v[2].into())));
        } else if let Some(s) = a.strip_prefix("drag=") {
            let p: Vec<(f32, Vec2)> = s.split('>').map(point).collect();
            hand.push((p[0].0, Do::Down(p[0].1)));
            for w in p.windows(2) {
                let n = ((w[1].0 - w[0].0) * 60.0).ceil().max(1.0);
                for i in 1..=n as usize {
                    let k = i as f32 / n;
                    hand.push((w[0].0 + (w[1].0 - w[0].0) * k, Do::Move(w[0].1.lerp(w[1].1, k))));
                }
            }
            let e = p[p.len() - 1];
            hand.push((e.0 + 0.01, Do::Up(e.1)));
        }
    }
    hand.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut p = Play::new(1.0, 800.0);
    p.now.hour = num("hour", 15.0) as u8;
    p.now.minute = (num("hour", 15.0).fract() * 60.0) as u8;
    let day = get("date", "").split_once('-').and_then(|(m, d)| Some((m.parse::<u8>().ok()?, d.parse::<u8>().ok()?)));
    (p.now.month, p.now.day) = day.unwrap_or((p.now.month, p.now.day));
    p.pet.mood.level = num("mood", 70.0);
    p.pet.memory.born = get("born", "").parse().unwrap_or(if day.is_some() { p.now.unix - 4e6 } else { 0.0 });
    if day.is_some() {
        // In those weeks it has given all its hints.
        p.pet.memory.knows = u8::MAX & !Memory::BERTH;
    }
    if !get("berth", "").is_empty() {
        // They have pulled its bed there some night before.
        p.pet.memory.knows |= Memory::BERTH;
    }
    for _ in 0..num("fed", 0.0) as usize {
        p.pet.mood.care(gaga_core::mood::Care::Food(false), p.now.later(-num("ago", 0.0) as f64));
    }
    let deed = |name: &str| gaga_core::acts::together::find(name).unwrap_or_else(|| panic!("nothing called {name:?} is done together"));
    for d in args.iter().filter_map(|a| a.strip_prefix("did=")) {
        let (name, n) = d.split_once(':').unwrap_or((d, "1,0"));
        let mut n = n.split(',').map(|n| n.parse().unwrap());
        let (times, far) = (n.next().unwrap_or(1), n.next().unwrap_or(0));
        let (step, day) = (n.next().unwrap_or(times), gaga_core::mood::today(p.now) - 1);
        p.pet.memory.deeds[deed(name)] = gaga_core::memory::Past { times, far, step, day, last: p.now.unix - 86_400.0 };
    }
    if !get("mark", "").is_empty() {
        for name in get("mark", "").split(',') {
            *p.pet.memory.left(deed(name)) = Some((deed(name), p.now.unix + 3600.5));
        }
    }
    let grown = get("grow", "");
    if !grown.is_empty() {
        let text = format!("{}{}\n", p.pet.save(), grown.replace(';', "\n"));
        p.pet.load(&text);
    }
    // A finger plays, not a mouse: no word about keys.
    if args.iter().any(|a| a == "touch") {
        p.pet.means = gaga_core::pet::Means::Touch;
    }
    p.pet.settings.size = num("size", 1.0) as u8;
    // A desktop with finer pixels: everything is drawn so much bigger.
    let zoom = num("zoom", 1.0);
    p.pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0 * zoom, h: 900.0 * zoom, scale: zoom }];
    p.pet.spot *= zoom;
    p.pet.home = p.pet.spot;
    p.pet.come_home();
    let Some(a) = gaga_core::acts::by_name(&name, &get("with", "")) else {
        println!("no act called {name:?}");
        return;
    };
    let two = |s: String| s.split_once(',').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
    if let Some((x, y)) = two(get("at", "")) {
        p.pet.spot = Vec2::new(1600.0 * x as f32, 900.0 * y as f32) * zoom;
        p.pet.home = p.pet.spot;
        p.pet.come_home();
    }
    p.rush = num("rush", 1.0);
    if let Some((gone, total)) = two(get("trip", "")) {
        let from = p.time().unix - gone;
        p.pet.memory.trip = Some(gaga_core::pond::Trip { from, until: from + total, total, ..Default::default() });
        p.pet.memory.trips = num("trips", 1.0) as u32;
    }
    let pair = |k: &str| get(k, "").split_once(',').map(|(x, y)| Vec2::new(x.parse().unwrap(), y.parse().unwrap()));
    if let Some(s) = pair("screen") {
        p.pet.areas = vec![Area { x: 0.0, y: 0.0, w: s.x, h: s.y, scale: num("scale", 1.0) }];
    }
    if let Some(s) = pair("beside") {
        let x = p.pet.areas[0].w;
        p.pet.areas.push(Area { x, y: 0.0, w: s.x, h: s.y, scale: num("scale", 1.0) });
    }
    if let Some(spot) = pair("spot") {
        (p.pet.spot, p.pet.home) = (spot, spot);
    }
    if let Ok(seed) = get("seed", "").parse() {
        p.pet.rng = Rng::new(seed);
    }
    p.pet.world.quiet = num("quiet", 0.0);
    p.pet.world.typing = num("typing", 0.0) > 0.0;
    p.pet.come_home();
    if day.is_some() {
        // What stands beside it on such a day has been standing there for a while, and nobody was there.
        let quiet = std::mem::replace(&mut p.pet.world.quiet, 100.0);
        p.run(1.7);
        p.pet.world.quiet = quiet;
    }
    // As fast as in real life: a pinch is answered at once.
    p.pet.play(a, if name == "react" { 0.08 } else { 0.3 });
    if !get("mouth", "").is_empty() {
        assert!(gaga_core::acts::together::says_no(&mut p.pet, &get("mouth", "")), "it has no such way to say no");
    }
    let home = p.pet.spot;
    let unit = p.pet.unit();
    let desk = |v: Vec2| home + Vec2::new(v.x, -v.y) * unit;
    let start = p.t;
    let cells = (secs / every).ceil() as usize;
    let (wide, from, follow, xray) = (num("wide", cell as f32) as i32, num("from", 0.0), num("follow", 0.0) > 0.0, num("xray", 0.0));
    let secs = secs + from;
    let mut s = Sheet::new(wide as usize * cols, cell as usize * cells.div_ceil(cols), bg);
    let frames = get("frames", "");
    let points = args.iter().any(|a| a.starts_with("move="));
    let mut seen: Option<Vec2> = None;
    let mut open = false;
    let (steps, mut track) = (get("steps", ""), String::new());
    let mut i = 0;
    let mut next = 0;
    let mut was = p.pet.doing();
    println!("  0.00s {was}");
    for f in 0..(secs * 60.0) as usize {
        let t = p.t - start;
        while next < hand.len() && hand[next].0 <= t {
            if let Do::Down(v) | Do::Move(v) | Do::Point(v) | Do::Up(v) = hand[next].1 {
                seen = Some(desk(v));
            }
            let e = match &hand[next].1 {
                Do::Belly(side, words) => {
                    p.pet.mutter(words, *side);
                    next += 1;
                    continue;
                }
                &Do::Down(v) => Pointer::Down(desk(v)),
                &Do::Move(v) | &Do::Point(v) => Pointer::Move(desk(v)),
                &Do::Up(v) => Pointer::Up(desk(v)),
                Do::Key => Pointer::Key,
                &Do::Choose(id) => {
                    println!("  {t:.2}s menu {id}");
                    p.pet.command(id);
                    if id == gaga_core::menu::id::CARD {
                        // As a shell does it when it is asked for that picture.
                        let c = p.pet.portrait(1.0);
                        std::fs::write(get("card", "shots/card.png"), gaga_core::png::write(&c)).unwrap();
                        p.pet.copied(gaga_core::portrait::Copied::Clipboard);
                    }
                    next += 1;
                    continue;
                }
                &Do::Over(line) => {
                    if !std::mem::replace(&mut open, line.is_some()) {
                        p.pet.menu();
                    }
                    match line {
                        Some(line) => p.pet.over(line),
                        None => p.pet.menu_closed(),
                    }
                    next += 1;
                    continue;
                }
            };
            p.pet.pointer(e);
            next += 1;
        }
        let said = p.pet.words().map(str::to_string);
        p.step();
        if !steps.is_empty() {
            let [a, b] = p.pet.feet();
            track.push_str(&format!("{t:.4} {} {} {} {} {} {} {}\n", p.pet.spot.x, p.pet.spot.y, a.x, a.y, b.x, b.y, p.pet.pose().yaw));
        }
        if p.pet.words().map(str::to_string) != said {
            if let Some(w) = p.pet.words() {
                println!("  {t:.2}s says {w}");
            }
        }
        if p.pet.doing() != was {
            was = p.pet.doing();
            println!("  {t:.2}s {was}  mood {:.1}", p.pet.mood.level);
        }
        let shot = i < cells && t >= from + i as f32 * every;
        if !shot && (frames.is_empty() || t < from) {
            continue;
        }
        // The desktop stands still; the spot it began on is in the middle of the lower part of each cell.
        let (areas, feet) = (p.pet.areas.clone(), p.pet.spot);
        let fr = p.pet.frame();
        let mid = if follow { feet } else { home };
        let (ox, oy) = (wide / 2 - mid.x as i32, cell - cell / 6 - mid.y as i32);
        let cell_at = |s: &mut Sheet, x: i32, y: i32, clip: [i32; 4]| {
            s.paper(&wall, x + ox, y + oy, clip);
            s.lay(fr.body, x + ox + fr.x, y + oy + fr.y, clip);
            s.lay(fr.air, x + ox + fr.x, y + oy + fr.y, clip);
            let place = |u: i32, v: i32| Vec2::new((u - x - ox) as f32, (v - y - oy) as f32);
            if follow {
                let ground = feet.y + 12.0;
                s.tint(clip, |u, v| {
                    let q = place(u, v);
                    let (d, long) = (q.x.rem_euclid(50.0), if q.x.rem_euclid(100.0) < 1.5 { 12.0 } else { 6.0 });
                    (d < 1.5 && q.y >= ground && q.y < ground + long).then_some(([110, 120, 135], 1.0))
                });
            }
            s.tint(clip, |u, v| {
                let q = place(u, v);
                (!areas.iter().any(|a| q.x >= a.x && q.x < a.x + a.w && q.y >= a.y && q.y < a.y + a.h)).then_some(([52, 56, 66], 1.0 - xray * 0.35))
            });
            if let Some(m) = seen.filter(|_| points) {
                // An arrow.
                s.tint(clip, |u, v| {
                    let q = place(u, v) - m;
                    let inside = |k: f32| q.x >= -k && q.y >= 1.6 * q.x - 1.5 * k && q.y <= 17.0 + 1.5 * k - 0.45 * q.x && q.x <= 11.0 + k;
                    if inside(0.0) { Some(([20, 20, 24], 1.0)) } else if inside(1.5) { Some(([255, 255, 255], 1.0)) } else { None }
                });
            }
        };
        if shot {
            let (x, y) = ((i % cols) as i32 * wide, (i / cols) as i32 * cell);
            cell_at(&mut s, x, y, [x, y, x + wide - 2, y + cell - 2]);
            i += 1;
        }
        if !frames.is_empty() && f % 2 == 0 && t >= from {
            let mut one = Sheet::new(wide as usize, cell as usize, bg);
            cell_at(&mut one, 0, 0, [0, 0, wide, cell]);
            one.save(&format!("{frames}/{:05}.png", f / 2));
        }
    }
    s.save(&get("out", &format!("shots/act-{name}.png")));
    if !steps.is_empty() {
        std::fs::write(&steps, track).unwrap();
    }
}

/// Strength of every frequency from 0 to half the rate. `x` has a length that is a power of two.
fn spectrum(x: &[f32]) -> Vec<f32> {
    let n = x.len();
    let bits = n.trailing_zeros();
    let mut a: Vec<Vec2> = (0..n).map(|i| Vec2::new(x[i.reverse_bits() >> (usize::BITS - bits)], 0.0)).collect();
    let mut half = 1;
    while half < n {
        for k in 0..half {
            let w = Vec2::from_angle(-std::f32::consts::PI * k as f32 / half as f32);
            for i in (k..n).step_by(half * 2) {
                let q = w.rotate(a[i + half]);
                a[i + half] = a[i] - q;
                a[i] += q;
            }
        }
        half *= 2;
    }
    a[..n / 2].iter().map(|c| c.length()).collect()
}

/// Letters of 3 by 5 dots: every octal digit is a row.
fn label(s: &mut Sheet, x: usize, y: usize, words: &str) {
    const AZ: [u16; 26] = [
        0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o72227, 0o11152, 0o55655, 0o44447, 0o57755,
        0o65555, 0o25552, 0o65644, 0o25573, 0o65655, 0o34216, 0o72222, 0o55557, 0o55552, 0o55775, 0o55255, 0o55222, 0o71247,
    ];
    const DIGITS: [u16; 10] = [0o75557, 0o26227, 0o61247, 0o61216, 0o55711, 0o74616, 0o34757, 0o71222, 0o75757, 0o75716];
    for (i, c) in words.chars().enumerate() {
        let dots = match c.to_ascii_uppercase() {
            c @ 'A'..='Z' => AZ[c as usize - 'A' as usize],
            c @ '0'..='9' => DIGITS[c as usize - '0' as usize],
            '-' => 0o00700,
            '.' => 0o00002,
            _ => 0,
        };
        for k in 0..60 {
            let (u, v) = (k % 6, k / 6);
            if dots >> (14 - (v / 2 * 3 + u / 2)) & 1 == 1 {
                s.px[(y + v) * s.w + x + i * 8 + u] = [40, 44, 52];
            }
        }
    }
}

fn wav(path: &str, x: &[f32]) {
    let mut f = Vec::with_capacity(44 + x.len() * 2);
    let bytes = x.len() as u32 * 2;
    f.extend(b"RIFF");
    f.extend((36 + bytes).to_le_bytes());
    f.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    f.extend(synth::RATE.to_le_bytes());
    f.extend((synth::RATE * 2).to_le_bytes());
    f.extend(b"\x02\0\x10\0data");
    f.extend(bytes.to_le_bytes());
    f.extend(x.iter().flat_map(|v| ((v * 32767.0).round() as i16).to_le_bytes()));
    std::fs::write(path, f).unwrap();
}

/// Plays sounds as a shell does: each at its time, in seconds.
fn play(score: &[(f32, Cue)]) -> Vec<f32> {
    let mut out = Vec::<f32>::new();
    for (take, (at, cue)) in score.iter().enumerate() {
        let (x, speed) = (synth::render(cue, take as u32), cue.speed());
        let from = (at * synth::RATE as f32) as usize;
        let n = ((x.len() - 1) as f32 / speed) as usize;
        out.resize(out.len().max(from + n), 0.0);
        for (i, o) in out[from..from + n].iter_mut().enumerate() {
            let at = i as f32 * speed;
            let (a, b) = (x[at as usize], x[at as usize + 1]);
            *o += cue.gain * (a + (b - a) * at.fract());
        }
    }
    out
}

/// A hand at work, for ears: a short pinch; a long pull, notch by notch; one that is given back gently; eight pinches in a
/// row, up the scale; and the same pull in low spirits, on an ordinary day, and happy.
fn hand(r: Region) -> Vec<f32> {
    let (mut score, mut now) = (vec![], 0.0);
    let mut pull = |far: f32, up: u32, last: Cue, wait: f32| {
        let pitch = synth::band(r) * synth::climb(r, up);
        score.push((now, Cue::new(Sound::SquishIn, pitch, 0.5)));
        now += 0.15;
        for i in 1..=(far * 7.0) as u32 {
            score.push((now, Cue { pull: i as f32 / 7.0, ..Cue::new(Sound::Stretch, pitch, 0.7) }));
            now += 0.13;
        }
        score.push((now, last));
        now += wait;
    };
    let duang = |far: f32, up| Cue { pull: far, ..Cue::new(Sound::duang(r), synth::climb(r, up), 0.45 + 0.55 * far) };
    pull(0.1, 0, duang(0.1, 0), 1.5);
    pull(1.0, 0, duang(1.0, 0), 2.0);
    pull(0.6, 0, Cue::new(Sound::SquishOut, 0.95, 0.35), 1.5);
    for up in 0..8 {
        pull(0.1, up, duang(0.4, up), 0.5);
    }
    let own = gaga_core::soft::flesh(r).tone;
    for (pace, sticky) in [(0.8, 0.18), (1.0, 0.0), (1.0, -0.03)] {
        let ring = Ring { hz: own.hz * pace, damp: own.damp + sticky, snap: 0.75 / pace };
        pull(0.9, 0, Cue { ring: Some(ring), ..duang(0.9, 0) }, 2.0);
    }
    play(&score)
}

/// Made to quack without end it gets hoarse; left alone for a while, its voice is back.
fn hoarse() -> Vec<f32> {
    let (mut throat, mut score) = (Throat::default(), vec![]);
    for i in 0..26 {
        let at = if i < 24 { i as f32 * 0.35 } else { 7.0 + i as f32 * 0.35 };
        let mut cues = vec![Cue::new([Sound::Quack, Sound::Ga, Sound::Surprise][i % 3], 1.0, 1.0)];
        throat.tire(&mut cues, at as f64);
        score.extend(cues.into_iter().map(|c| (at, c)));
    }
    play(&score)
}

fn sounds(dir: &str) {
    const TAKES: u32 = 4;
    std::fs::create_dir_all(dir).unwrap();
    for r in [Region::CheekL, Region::Belly, Region::Head, Region::WingL] {
        wav(&format!("{dir}/hand-{r:?}.wav"), &hand(r));
    }
    wav(&format!("{dir}/hoarse.wav"), &hoarse());
    let rate = synth::RATE as f32;
    let cols = 6;
    let (cw, wave, spec) = (330usize, 56usize, 150usize);
    let ch = 22 + wave + spec + 14;
    let mut s = Sheet::new(cw * cols, ch * Sound::COUNT.div_ceil(cols), [244, 244, 240]);
    println!("name          seconds  loudness   peak   ms to make");
    for (n, sound) in Sound::all().enumerate() {
        let name = format!("{sound:?}");
        let mut slow = f32::MAX;
        for take in 0..TAKES {
            let t = Instant::now();
            let x = synth::make(sound, take);
            slow = slow.min(t.elapsed().as_secs_f32() * 1e3);
            wav(&format!("{dir}/{name}-{take}.wav"), &x);
        }
        let x = synth::make(sound, 0);
        let peak = 20.0 * x.iter().fold(1e-9f32, |a, v| a.max(v.abs())).log10();
        let (secs, loud) = (x.len() as f32 / rate, synth::loud(&x));
        println!("{name:12}  {secs:6.3}   {loud:6.1}   {peak:6.1}   {slow:5.2}");
        // One cell: name, the wave with the beak drawn over it, and what it is made of from 80 Hz to 12 kHz.
        let (x0, y0) = (n % cols * cw + 6, n / cols * ch + 6);
        let w = cw - 12;
        label(&mut s, x0, y0, &format!("{name}  {:.0} MS  {loud:.0} DB", secs * 1000.0));
        let at = |c: usize| (c as f32 / w as f32 * x.len() as f32) as usize;
        let mid = y0 + 16 + wave / 2;
        let top = 10f32.powf(peak / 20.0);
        for c in 0..w {
            let part = &x[at(c)..at(c + 1).max(at(c) + 1)];
            let (lo, hi) = part.iter().fold((0f32, 0f32), |(l, h), &v| (l.min(v), h.max(v)));
            let px = |v: f32| (mid as f32 - v / top * wave as f32 * 0.48) as usize;
            for y in px(hi)..=px(lo) {
                s.px[y * s.w + x0 + c] = [70, 110, 190];
            }
            let open = synth::mouth(sound, at(c) as f32 / rate);
            if open > 0.0 {
                s.px[px(open * top) * s.w + x0 + c] = [230, 120, 40];
            }
        }
        // Short sounds are looked at through a short window: when against how high.
        let size = (x.len() / 14).next_power_of_two().clamp(256, 2048);
        let y1 = y0 + 16 + wave;
        let mel = |v: f32| 700.0 * ((v * (1.0f32 + 12000.0 / 700.0).ln() + (1.0 - v) * (1.0f32 + 80.0 / 700.0).ln()).exp() - 1.0);
        let grid: Vec<Vec<f32>> = (0..w).map(|c| {
            let mut b = vec![0.0; 4096];
            for (i, b) in b[..size].iter_mut().enumerate() {
                let k = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos();
                *b = k * (at(c) + i).checked_sub(size / 2).and_then(|i| x.get(i)).unwrap_or(&0.0);
            }
            spectrum(&b)
        }).collect();
        let most = grid.iter().flatten().fold(1e-9f32, |a, &v| a.max(v));
        for (c, g) in grid.iter().enumerate() {
            for r in 0..spec {
                let f = mel(1.0 - r as f32 / spec as f32) * 4096.0 / rate;
                let v = g[f as usize] + (g[f as usize + 1] - g[f as usize]) * f.fract();
                let v = (1.0 + 20.0 * (v / most).max(1e-6).log10() / 60.0).clamp(0.0, 1.0) * 4.0;
                const HEAT: [[f32; 3]; 6] =
                    [[8.0, 8.0, 20.0], [80.0, 18.0, 110.0], [190.0, 50.0, 90.0], [250.0, 140.0, 50.0], [252.0, 250.0, 190.0], [255.0; 3]];
                let (a, b) = (HEAT[v as usize], HEAT[v as usize + 1]);
                s.px[(y1 + r) * s.w + x0 + c] = [0, 1, 2].map(|q| (a[q] + (b[q] - a[q]) * v.fract()) as u8);
            }
            // Lines at 1 kHz and 6 kHz, and a tooth every tenth of a second.
            for hz in [1000.0f32, 6000.0] {
                let v = ((1.0 + hz / 700.0).ln() - (1.0f32 + 80.0 / 700.0).ln()) / ((1.0f32 + 12000.0 / 700.0).ln() - (1.0f32 + 80.0 / 700.0).ln());
                if c % 6 < 2 {
                    s.px[(y1 + ((1.0 - v) * spec as f32) as usize) * s.w + x0 + c] = [120, 150, 150];
                }
            }
            if c > 0 && (at(c) as f32 / rate * 10.0) as u32 != (at(c - 1) as f32 / rate * 10.0) as u32 {
                for y in y1 + spec..y1 + spec + 5 {
                    s.px[y * s.w + x0 + c] = [40, 44, 52];
                }
            }
        }
    }
    s.save(&format!("{dir}/sounds.png"));
}

fn bench() {
    let t = Instant::now();
    let mut rig = Rig::new();
    println!("build {:.1} ms, {:?} corners, triangles", t.elapsed().as_secs_f32() * 1e3, rig.counts());
    for (name, unit, w, h) in [("100%", 100.0f32, 350usize, 320usize), ("150%", 150.0, 525, 480), ("200%", 200.0, 700, 640)] {
        let mut r = Raster::new(w, h);
        let mut c = Canvas::new(w, h);
        let p = Pose::default();
        let cam = Cam::new(w as f32 / 2.0, h as f32 - 45.0, unit, TILT);
        let (mut a, mut b, mut best) = (0.0, 0.0, f64::MAX);
        // The dearest there is to bend: a cheek between fingers.
        let mut held = Soft::default();
        held.grab(Region::CheekL, Vec3::new(look::CHEEK[0], look::CHEEK[1], 0.4), Vec3::X);
        if let Some(q) = held.held() {
            q.pull.x = Vec3::new(0.3, 0.0, 0.1);
        }
        let mut pinched = f64::MAX;
        let n = 60;
        for _ in 0..n {
            let t = Instant::now();
            rig.bend(&p, &held, &cam);
            pinched = pinched.min(t.elapsed().as_secs_f64());
            c.clear(w, h);
            let t = Instant::now();
            rig.bend(&p, &Soft::default(), &cam);
            let m = t.elapsed().as_secs_f64();
            let t = Instant::now();
            rig.draw(&mut r, &mut c.px, &p, true, unit);
            let d = t.elapsed().as_secs_f64();
            a += m;
            b += d;
            best = best.min(m + d);
        }
        println!("{name}: bend {:.2} ms, draw {:.2} ms, best whole {:.2} ms; best bend with a cheek pinched {:.2} ms", a / n as f64 * 1e3, b / n as f64 * 1e3, best * 1e3, pinched * 1e3);
    }
    // From the finger to the first sound: the shells ask for it as soon as `pointer` is done.
    let mut p = Play::new(1.0, 800.0);
    let mut best = [f64::MAX; 2];
    for _ in 0..12 {
        let at = p.pet.where_is(Vec3::new(0.1, 0.45, 0.55));
        for (best, e) in best.iter_mut().zip([Pointer::Down(at), Pointer::Up(at)]) {
            let t = Instant::now();
            p.pet.pointer(e);
            assert!(!p.pet.cues().is_empty());
            *best = best.min(t.elapsed().as_secs_f64());
            p.pet.tick(1.0 / 60.0, p.now);
        }
        // Not so often that it blows up.
        for _ in 0..240 {
            p.t += 1.0 / 60.0;
            p.pet.tick(1.0 / 60.0, p.now.later(p.t as f64));
        }
        p.pet.frame();
        p.pet.cues();
    }
    println!("finger to sound: pressed {:.3} ms, let go {:.3} ms", best[0] * 1e3, best[1] * 1e3);
    for (name, with) in [("idle", ""), ("sign", "hold:0")] {
        let mut p = Play::new(1.0, 800.0);
        p.pet.play(gaga_core::acts::by_name(name, with).expect("no such act"), 0.0);
        p.run(2.0);
        let (mut best, mut pictures) = (f64::MAX, 0.0);
        for _ in 0..600 {
            pictures += p.pet.pace() / 60.0;
            let t = Instant::now();
            p.step();
            best = best.min(t.elapsed().as_secs_f64());
        }
        println!("{name}: best whole {:.2} ms, {:.0} pictures per second", best * 1e3, pictures / 10.0);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let s = |i: usize| a.get(i).map(String::as_str);
    let num = |i: usize, d: f32| s(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match s(0) {
        Some("looks") => looks(s(1).unwrap_or("shots/looks.png")),
        Some("dress") => dressed(s(1).unwrap_or("shots/dress.png"), s(2).and_then(|k| k.parse().ok())),
        Some("hero") => hero(s(1).unwrap_or("shots/hero.png")),
        Some("film") => {
            film(s(1).unwrap_or(""), a.get(2..).unwrap_or(&[]));
        }
        Some("act") => act(&a[1..]),
        Some("game") => game::run(&a[1..]),
        Some("sounds") => sounds(s(1).unwrap_or("shots/sounds")),
        Some("signs") => signs::signs(s(1).unwrap_or("shots/signs")),
        Some("ages") => ages::ages(s(1).unwrap_or("shots/ages")),
        Some("bench") => bench(),
        Some("pulls") => pulls::pulls(&a[1..]),
        Some("rest") => rest::rest(num(1, 8.0), num(2, 1.0), s(3).map(|a| (a, s(4).unwrap_or("")))),
        Some("memory") => rest::memory(num(1, 1.0), s(2).map(|a| (a, s(3).unwrap_or("")))),
        Some("pages") => rest::pages(num(1, 2.0), s(2).unwrap_or("shots/perf")),
        Some("same") => rest::same(num(1, 8.0), num(2, 1.0), s(3).map(|a| (a, s(4).unwrap_or("")))),
        Some("bed") => bed(&a[1..]),
        Some("flat") => flat::flat(&a[1..]),
        Some("pose") => sheets::poses(&a[1..]),
        Some("look") => sheets::look(s(1).unwrap_or("shots/look")),
        Some("edge") => sheets::edge(),
        Some("widths") => sheets::widths(),
        Some("face") => faces::main(&a[1..]),
        Some("shots") => compare::shots(s(1).unwrap_or("shots/now"), s(2) == Some("fine")),
        Some("diff") => compare::diff(s(1).unwrap_or("shots/old"), s(2).unwrap_or("shots/now"), s(3).unwrap_or("shots/diff.png")),
        _ => println!("studio looks | hero | film NAME | pulls SPOT ... | act NAME ... | game NAME ... | flat ... | bed ... | sounds | signs | bench | rest | memory | pages | same | shots DIR | diff OLD NEW   (see the top of crates/studio/src/main.rs)"),
    }
}

/// The bed. Without a name: one picture, for a quick look. `studio bed all [DIR]`: the pictures to judge it by.
/// `studio bed bench`: what it costs, next to the duck alone.
fn bed(args: &[String]) {
    match args.first().map(String::as_str) {
        Some("all") => return bed_sheets(args.get(1).map_or("shots/bed", String::as_str)),
        Some("bench") => return bed_bench(),
        _ => {}
    }
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let num = |k: &str, d: f32| get(k, &d.to_string()).parse::<f32>().unwrap_or(d);
    let bg = u32::from_str_radix(&get("bg", "e2e8ee"), 16).unwrap_or(0xe2e8ee);
    let mut p = sleeper(&get("with", "asleep"), num("hour", 14.0) as u8, num("zoom", 2.5));
    p.run(num("t", 4.9));
    let fr = p.pet.frame();
    let mut s = Sheet::new(fr.body.w, fr.body.h, rgb(bg));
    let (w, h) = (s.w as i32, s.h as i32);
    lay(&mut s, &mut p, 0, 0, [0, 0, w, h]);
    s.save(&get("out", "shots/bed/now.png"));
}

fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// The pet in the middle of the act, `zoom` times the usual size.
fn sleeper(with: &str, hour: u8, zoom: f32) -> Play {
    let mut p = Play::new(zoom, 800.0);
    p.pet.settings.size = 1;
    p.now.hour = hour;
    p.pet.play(gaga_core::acts::by_name("sleep", with).unwrap(), 0.0);
    p
}

/// This moment; (x, y) is where the corner of the usual picture goes, however big this one is.
fn lay(s: &mut Sheet, p: &mut Play, x: i32, y: i32, clip: [i32; 4]) {
    let (spot, unit) = (p.pet.spot, p.pet.unit());
    let fr = p.pet.frame();
    let [left, _, up, _] = gaga_core::props::bed::room();
    let (x, y) = (x + fr.x - (spot.x - left * unit).floor() as i32, y + fr.y - (spot.y - up * unit).floor() as i32);
    s.lay(fr.body, x, y, clip);
    s.lay(fr.air, x, y, clip);
}

/// Wallpaper with little flowers, dark, or nearly white.
fn ground(kind: usize, x: usize, y: usize) -> [u8; 3] {
    match kind {
        0 => [28, 30, 36],
        1 => [248, 248, 250],
        _ => {
            let (u, v) = (x as f32, y as f32);
            let row = (v / 46.0).floor();
            let q = Vec2::new((u / 58.0 + row * 0.5).rem_euclid(1.0) - 0.5, (v / 46.0).fract() - 0.5) * Vec2::new(58.0, 46.0);
            let a = q.y.atan2(q.x);
            let petal = 6.4 + 3.0 * (a * 5.0 + row).cos();
            if q.length() < 2.6 { [250, 214, 120] } else if q.length() < petal { if row as i32 % 2 == 0 { [231, 142, 150] } else { [126, 160, 214] } } else { [236, 226, 206] }
        }
    }
}

fn bed_sheets(dir: &str) {
    // The real size on three grounds: at night, and by day.
    let (w, h) = (420usize, 316usize);
    let mut s = Sheet::new(w * 3, h * 2, [0; 3]);
    for y in 0..h * 2 { for x in 0..w * 3 { s.px[y * w * 3 + x] = ground(x / w, x, y) } }
    for (row, with) in ["asleep night", "asleep day"].into_iter().enumerate() {
        let mut p = sleeper(with, 22, 1.0);
        p.run(4.9);
        for k in 0..3 { lay(&mut s, &mut p, (k * w + 10) as i32, (row * h + 8) as i32, [0, 0, 1260, 632]) }
    }
    s.save(&format!("{dir}/hero.png"));
    for (name, with, bg) in [("big", "asleep night", 0x2A2C3A), ("day", "asleep day", 0xE4EAF0)] {
        let mut p = sleeper(with, 22, 2.5);
        p.run(4.9);
        let (w, h) = { let f = p.pet.frame(); (f.body.w, f.body.h) };
        let mut s = Sheet::new(w + 40, h + 40, rgb(bg));
        lay(&mut s, &mut p, 20, 20, [0, 0, w as i32 + 40, h as i32 + 40]);
        s.save(&format!("{dir}/{name}.png"));
    }
    // Six seconds of sleep; the bar below shows how far they have gone.
    strip(&format!("{dir}/sleep.png"), "asleep night", 22, 1.25, 0x2A2C3A, 4, &(0..12).map(|k| 5.1 + k as f32 * 0.5).collect::<Vec<_>>(), &[]);
    // The quilt comes up in two seconds; then somebody pinches the belly through it and lets go.
    let mut at: Vec<f32> = [0.02, 0.22, 0.42, 0.62, 0.80, 0.92, 1.04, 1.16, 1.30, 1.45, 1.82, 2.10].to_vec();
    at.extend([3.0, 3.12, 3.30, 3.56, 3.62, 3.68, 3.76, 4.4]);
    let from = Vec2::new(0.22, 0.74);
    let to = from + Vec2::new(0.02, -0.32);
    strip(&format!("{dir}/tuck.png"), "tuck day", 14, 1.25, 0xE4EAF0, 4, &at, &[(3.06, from), (3.30, to), (3.56, to)]);
    // The empty bed on the turntable; then single pieces.
    let (cw, ch) = (440usize, 360usize);
    let mut s = Sheet::new(cw * 4, ch * 3, rgb(0xE4EAF0));
    let mut rig = Rig::new();
    // `mid`: where the middle of the floor is; without it the thing itself is in the middle.
    let mut one = |s: &mut Sheet, what: &str, t: f32, unit: f32, mid: Option<Vec2>, i: usize| {
        let show = gaga_core::props::bed::show(what);
        let (w, h) = (cw * 2, ch * 2);
        let at = mid.unwrap_or(Vec2::new(cw as f32, ch as f32 * 1.4));
        let cam = Cam::new(at.x, at.y, unit, 0.46);
        let mut r = Raster::new(w, h);
        let mut c = Canvas::new(w, h);
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        rig.pin(&Pose::default(), &Soft::default());
        show(&mut rig, &cam, t);
        rig.draw(&mut r, &mut c.px, &Pose::default(), false, unit);
        let (x, y) = ((i % 4 * cw) as i32, (i / 4 * ch) as i32);
        let (mut dx, mut dy) = (0, 0);
        if mid.is_none() {
            let full = |k: &usize| c.px[*k][3] > 0;
            let (a, b) = ((0..w * h).filter(full).map(|k| k % w), (0..w * h).filter(full).map(|k| k / w));
            let half = |l: (usize, usize)| (l.0 + l.1) as i32 / 2;
            dx = cw as i32 / 2 - half(a.fold((w, 0), |m, v| (m.0.min(v), m.1.max(v))));
            dy = ch as i32 / 2 - half(b.fold((h, 0), |m, v| (m.0.min(v), m.1.max(v))));
        }
        s.lay(&c, x + dx, y + dy, [x, y, x + cw as i32, y + ch as i32]);
    };
    for k in 0..7 { one(&mut s, "empty", k as f32 * std::f32::consts::TAU / 7.0 / 0.8, 104.0, Some(Vec2::new(228.0, 250.0)), k) }
    one(&mut s, "", 0.0, 104.0, Some(Vec2::new(228.0, 250.0)), 7);
    for (k, (what, unit)) in [("pillow", 190.0), ("cap", 250.0), ("lamp+night", 420.0), ("slippers", 420.0)].into_iter().enumerate() {
        one(&mut s, what, 0.0, unit, None, 8 + k);
    }
    s.save(&format!("{dir}/turn.png"));
}

/// Moments of the act side by side. `hand`: when the fingers are where (stage); they take hold at the first and let go after the last.
#[allow(clippy::too_many_arguments)]
fn strip(out: &str, with: &str, hour: u8, zoom: f32, bg: u32, cols: usize, at: &[f32], hand: &[(f32, Vec2)]) {
    let mut p = sleeper(with, hour, zoom);
    let [left, right, up, down] = gaga_core::props::bed::room();
    let (cw, ch) = (((left + right) * 100.0 * zoom) as usize + 8, ((up + down) * 100.0 * zoom) as usize + 16);
    let mut s = Sheet::new(cw * cols, ch * at.len().div_ceil(cols), rgb(bg));
    let start = p.t;
    let desk = |p: &Play, v: Vec2| p.pet.spot + Vec2::new(v.x, -v.y) * p.pet.unit();
    let (mut down, mut done, mut tip) = (false, false, None);
    for (i, &t) in at.iter().enumerate() {
        while p.t - start < t {
            let now = p.t - start;
            if let (Some(a), Some(b)) = (hand.first(), hand.last()) {
                if !down && !done && now >= a.0 {
                    down = true;
                    let q = desk(&p, a.1);
                    p.pet.pointer(Pointer::Move(q));
                    p.pet.pointer(Pointer::Down(q));
                } else if down {
                    let k = hand.iter().rposition(|h| h.0 <= now).unwrap_or(0);
                    let e = hand[(k + 1).min(hand.len() - 1)];
                    let v = hand[k].1.lerp(e.1, ((now - hand[k].0) / (e.0 - hand[k].0).max(0.01)).clamp(0.0, 1.0));
                    let q = desk(&p, v);
                    tip = Some(q);
                    p.pet.pointer(Pointer::Move(q));
                    if now >= b.0 {
                        p.pet.pointer(Pointer::Up(q));
                        (down, done) = (false, true);
                    }
                }
            }
            p.step();
        }
        let (x, y) = ((i % cols * cw) as i32, (i / cols * ch) as i32);
        lay(&mut s, &mut p, x + 4, y + 4, [x, y, x + cw as i32, y + ch as i32]);
        // How far along it is.
        let full = (cw - 40) as f32 * (t - at[0]) / (at[at.len() - 1] - at[0]);
        for u in 0..cw - 40 {
            for v in 0..3 {
                let c = &mut s.px[(y as usize + ch - 7 + v) * cw * cols + x as usize + 20 + u];
                *c = if (u as f32) < full.max(3.0) { [255, 178, 80] } else { c.map(|a| (a as u16 * 7 / 8 + 128 / 8) as u8) };
            }
        }
        if let (true, Some(tip)) = (down, tip) {
            // The finger tip.
            let q = tip - p.pet.spot;
            let r = p.pet.unit();
            let mid = Vec2::new(x as f32 + 4.0 + left * r + q.x, y as f32 + 4.0 + up * r + q.y);
            for v in -10..=10i32 { for u in -10..=10i32 {
                let d = Vec2::new(u as f32, v as f32).length();
                let (a, b) = ((mid.x as i32 + u) as usize, (mid.y as i32 + v) as usize);
                if (6.5..9.5).contains(&d) && a < cw * cols && b < s.h { s.px[b * cw * cols + a] = if d < 8.0 { [255, 255, 255] } else { [70, 60, 80] } }
            } }
        }
    }
    s.save(out);
}

/// Milliseconds per picture at the usual size: the duck alone, and the whole bed with it, turn by turn.
fn bed_bench() {
    let mut a = Play::new(1.0, 800.0);
    a.pet.settings.size = 1;
    a.pet.play(gaga_core::acts::by_name("idle", "").unwrap(), 0.0);
    a.run(0.5);
    // What a second duck costs, awake or in bed: everything besides the bed is there twice, too.
    let own = || std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find_map(|l| l.strip_prefix("RssAnon:")?.trim().split(' ').next()?.parse::<f32>().ok())).unwrap_or(0.0) / 1024.0;
    let before = own();
    let mut b = sleeper("asleep night", 22, 1.0);
    let duck = own() - before;
    let t = Instant::now();
    b.step();
    println!("first picture with everything made: {:.0} ms", t.elapsed().as_secs_f32() * 1e3);
    b.run(4.0);
    println!("private memory: {duck:.1} MB for the duck, {:.1} MB more with the bed", own() - before - duck);
    let (mut x, mut y) = (vec![], vec![]);
    for _ in 0..300 {
        for (p, l) in [(&mut a, &mut x), (&mut b, &mut y)] {
            let now = Now { unix: p.now.unix + p.t as f64, ..p.now };
            p.t += 1.0 / 60.0;
            p.pet.tick(1.0 / 60.0, now);
            let t = Instant::now();
            p.pet.frame();
            l.push(t.elapsed().as_secs_f64() * 1e3);
        }
    }
    for l in [&mut x, &mut y] { l.sort_by(f64::total_cmp) }
    // On a busy machine the quicker quarter says more than the median.
    for (name, l) in [("duck alone", &x), ("duck in bed", &y)] { println!("{name}: best {:.2} ms, quarter {:.2} ms, median {:.2} ms", l[0], l[75], l[150]) }
    println!("times as much: best {:.2}, quarter {:.2}, median {:.2}", y[0] / x[0], y[75] / x[75], y[150] / x[150]);
    let rig = Rig::new();
    let mut l: Vec<f32> = (0..7).map(|_| {
        let t = Instant::now();
        let k = gaga_core::props::bed::Kit::new(&rig, true, gaga_core::props::bed::Scene::Asleep);
        let ms = t.elapsed().as_secs_f32() * 1e3;
        std::hint::black_box(k.triangles());
        ms
    }).collect();
    l.sort_by(f32::total_cmp);
    let k = gaga_core::props::bed::Kit::new(&rig, true, gaga_core::props::bed::Scene::Asleep);
    println!("making it: best {:.0} ms, median {:.0} ms; {} triangles, {:.1} MB", l[0], l[3], k.triangles(), k.bytes() as f32 / 1e6);
}
