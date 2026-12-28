//! Does a change of the renderer change the picture? Both versions draw the same moments, then they are compared.
//!
//!   studio shots DIR [fine]        many moments at five sizes, one file each. `fine`: every pixel is the average of 16
//!                                  smaller ones, which is how it ought to look
//!   studio diff OLD NEW [OUT.png]  the largest and the mean difference; the worst places enlarged: old, new, difference
//!
//! The files hold the raw bytes of the canvas (colour already multiplied by alpha), so viewers show soft edges too dark.
use gaga_core::canvas::Canvas;
use gaga_core::glam::{Affine3A, Quat, Vec3};
use gaga_core::mesh::{Mesh, Texture};
use gaga_core::pose::*;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Paint, Region, Rig, TILT};
use gaga_core::shape;
use gaga_core::soft::Soft;
use std::path::Path;
use std::rc::Rc;

const UNITS: [f32; 5] = [74.0, 100.0, 150.0, 200.0, 268.0];

struct Scene {
    pose: Pose,
    soft: Soft,
    daylight: f32,
    tilt: f32,
    duck: bool,
    props: bool,
    /// Something is already on the canvas.
    ground: bool,
}

fn scenes() -> Vec<Scene> {
    let plain = |pose: Pose| Scene { pose, soft: Soft::default(), daylight: 1.0, tilt: TILT, duck: true, props: false, ground: false };
    let mut v: Vec<Scene> = crate::poses().into_iter().map(plain).collect();
    let pinch = |region: Region, at: Vec3, out: Vec3, pull: Vec3, steps: usize| {
        let mut s = Soft::default();
        let anchors = Rig::anchors(&Pose::default());
        s.grab(region, at, out);
        s.held().unwrap().pull.x = pull;
        s.bounce(-1.5);
        s.shake(Vec3::new(1.5, -0.8, 0.6));
        for _ in 0..steps {
            s.sway(&mut Pose::default(), 1.0 / 60.0);
            s.step(1.0 / 60.0, &anchors, Vec3::ZERO);
        }
        s
    };
    let cheek = pinch(Region::CheekL, Vec3::new(0.52, 1.08, 0.33), Vec3::new(0.8, 0.0, 0.6), Vec3::new(0.36, 0.06, 0.07), 9);
    let belly = pinch(Region::Belly, Vec3::new(0.1, 0.45, 0.55), Vec3::new(0.1, 0.0, 1.0), Vec3::new(0.3, -0.1, -0.1), 12);
    let yaw = |yaw: f32| Pose { yaw, ..Pose::default() };
    v.push(Scene { soft: cheek.clone(), ..plain(Pose { beak: 0.3, ..Pose::default() }) });
    v.push(Scene { soft: belly, ..plain(yaw(-0.4)) });
    v.push(Scene { soft: cheek, props: true, ..plain(Pose { breath: 1.0, tail: gaga_core::glam::Vec2::new(0.3, 0.2), ..yaw(0.5) }) });
    v.push(Scene { props: true, ground: true, ..plain(Pose::default()) });
    v.push(Scene { props: true, daylight: 0.25, tilt: 0.45, ..plain(yaw(1.0)) });
    v.push(Scene { props: true, duck: false, ..plain(Pose::default()) });
    v.push(Scene { ground: true, ..plain(Pose { roll: 0.7, pivot: 0.8, ..yaw(2.2) }) });
    v
}

/// One of everything an act may bring along: a fruit, a glass ball, cloth, ropes thick and thin, a picture.
struct Props(Vec<(Mesh, Affine3A, Paint)>);

impl Props {
    fn new() -> Self {
        let red = |_: Vec3, _: Vec3| Vec3::new(0.75, 0.08, 0.05);
        let fruit = Mesh::carve(&|p| shape::sphere(p, Vec3::ZERO, 0.2), Vec3::ZERO, Vec3::ONE, 10, 0.2, &red);
        let pillow = Mesh::carve(&|p| shape::ellipsoid(p, Vec3::ZERO, Vec3::new(0.6, 0.25, 0.4)), Vec3::ZERO, Vec3::ONE, 12, 0.2, &|_, _| Vec3::new(0.8, 0.85, 0.9));
        let line: Vec<Vec3> = (0..40).map(|i| { let t = i as f32 / 39.0 * 2.0 - 1.0; Vec3::new(t * 1.4, 0.3 + 1.5 * t * t, 0.95) }).collect();
        let rope = |r: f32| Mesh::tube(&line, &move |_| r, 8, &|t| if (t * 12.0) as i32 % 2 == 0 { Vec3::new(0.9, 0.3, 0.2) } else { Vec3::splat(0.9) });
        // A sheet of paper with a chequered picture: open at its rim, seen from one side only.
        let n = 6;
        let mut pos = Vec::new();
        let mut uv = Vec::new();
        let mut idx = Vec::new();
        for j in 0..=n {
            for i in 0..=n {
                let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                pos.push(Vec3::new(u - 0.5, 0.5 - v, 0.12 * (u * 5.0).sin()) * 0.7);
                uv.push(gaga_core::glam::Vec2::new(u, v));
                if i < n && j < n {
                    let k = (j * (n + 1) + i) as u32;
                    let d = k + n as u32 + 1;
                    idx.extend([k, d, d + 1, k, d + 1, k + 1]);
                }
            }
        }
        let mut sheet = Mesh::new(pos, idx);
        sheet.uv = uv;
        let rgb: Vec<u8> = (0..128 * 128).flat_map(|i| if (i % 128 / 16 + i / 128 / 16) % 2 == 0 { [240u8, 200, 90] } else { [60, 120, 170] }).collect();
        let picture = Rc::new(Texture::new(128, 128, &rgb, 0.7));
        let at = |x: f32, y: f32, z: f32| Affine3A::from_rotation_translation(Quat::from_rotation_y(0.4), Vec3::new(x, y, z));
        Props(vec![
            (fruit.clone(), at(0.75, 0.3, 0.7), Paint::SATIN),
            (fruit.clone(), at(-0.65, 0.95, 0.75), Paint::GLOSSY),
            (fruit, at(0.2, 0.25, 0.42), Paint { glow: 0.15, ..Paint::SOFT }),
            (pillow, at(-0.5, 0.35, -0.7), Paint::SOFT),
            (rope(0.022), at(0.0, 0.0, 0.0), Paint::SOFT),
            (rope(0.0035), at(0.0, 0.25, 0.1), Paint::SOFT),
            (sheet.clone(), at(1.1, 1.5, 0.2), Paint::picture(picture.clone(), false)),
            (sheet, at(-1.15, 1.6, 0.0), Paint::picture(picture, true)),
        ])
    }
}

/// `k`: so many times as large, each way.
fn paint(s: &Scene, rig: &mut Rig, props: &Props, unit: f32, k: usize) -> Canvas {
    let (w, h) = ((unit * 3.5) as usize * k, (unit * 3.2) as usize * k);
    let unit = unit * k as f32;
    let mut c = Canvas::new(w, h);
    if s.ground {
        for (i, p) in c.px.iter_mut().enumerate() {
            let (x, y) = ((i % w / k * k) as f32 / unit, (i / w / k * k) as f32 / unit);
            let a = ((x * 3.0).sin() * 0.5 + 0.5) * 255.0;
            *p = if (x * 4.0) as i32 % 2 == (y * 4.0) as i32 % 2 { [a as u8, (a * 0.5) as u8, 0, a as u8] } else { [30, 90, 60, 255] };
        }
    }
    let mut r = Raster::new(w, h);
    let cam = Cam::new(w as f32 / 2.0, h as f32 - 0.45 * unit, unit, s.tilt);
    rig.daylight = s.daylight;
    rig.bend(&s.pose, &s.soft, &cam);
    if s.props {
        for (m, at, paint) in &props.0 {
            rig.add(m, at, paint.clone(), &cam);
        }
    }
    rig.draw(&mut r, &mut c.px, &s.pose, s.duck, unit);
    c
}

/// Every pixel the average of `k` by `k`.
fn shrink(c: &Canvas, k: usize) -> Canvas {
    let (w, h) = (c.w / k, c.h / k);
    let mut o = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let mut s = [0u32; 4];
            for j in 0..k {
                for i in 0..k {
                    let p = c.px[(y * k + j) * c.w + x * k + i];
                    for q in 0..4 {
                        s[q] += p[q] as u32;
                    }
                }
            }
            let n = (k * k) as u32;
            o.px[y * w + x] = s.map(|v| ((v + n / 2) / n) as u8);
        }
    }
    o
}

pub fn shots(dir: &str, fine: bool) {
    std::fs::create_dir_all(dir).unwrap();
    let mut rig = Rig::new();
    let props = Props::new();
    let list = scenes();
    for unit in UNITS {
        for (i, s) in list.iter().enumerate() {
            let c = if fine { shrink(&paint(s, &mut rig, &props, unit, 4), 4) } else { paint(s, &mut rig, &props, unit, 1) };
            save(&Path::new(dir).join(format!("{unit:03}-{i:02}.png")), c.w, c.h, c.px.as_flattened());
        }
    }
    println!("{dir}: {} pictures", UNITS.len() * list.len());
}

fn save(path: &Path, w: usize, h: usize, bytes: &[u8]) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w as u32, h as u32);
    e.set_color(if bytes.len() == w * h * 4 { png::ColorType::Rgba } else { png::ColorType::Rgb });
    e.set_compression(png::Compression::Fast);
    e.write_header().unwrap().write_image_data(bytes).unwrap();
}

fn load(path: &Path) -> Option<Canvas> {
    let mut r = png::Decoder::new(std::fs::File::open(path).ok()?).read_info().ok()?;
    let (w, h) = (r.info().width as usize, r.info().height as usize);
    let mut c = Canvas::new(w, h);
    r.next_frame(c.px.as_flattened_mut()).ok()?;
    Some(c)
}

fn apart(a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
    std::array::from_fn(|k| a[k].abs_diff(b[k]))
}

/// The largest difference and where it is; sums for the mean; how many pixels are off by more than 2, 8 and 32.
#[derive(Default)]
struct Tally {
    max: u8,
    sum: f64,
    n: usize,
    over: [usize; 3],
}

impl Tally {
    fn add(&mut self, a: [u8; 4], b: [u8; 4]) {
        let d = apart(a, b);
        let m = *d.iter().max().unwrap();
        self.max = self.max.max(m);
        self.sum += d.iter().map(|&v| v as f64).sum::<f64>() / 4.0;
        self.n += 1;
        for (o, t) in self.over.iter_mut().zip([2, 8, 32]) {
            *o += (m > t) as usize;
        }
    }
    fn tell(&self, name: &str) {
        println!("  {name:8} max {:3}  mean {:.3}  off by more than 2: {:5}  8: {:4}  32: {:3}  of {} pixels", self.max, self.sum / self.n.max(1) as f64, self.over[0], self.over[1], self.over[2], self.n);
    }
}

pub fn diff(old: &str, new: &str, out: &str) {
    const TILE: usize = 16;
    let mut names: Vec<_> = std::fs::read_dir(old).unwrap().filter_map(|e| Some(e.ok()?.file_name().into_string().ok()?)).filter(|n| n.ends_with(".png")).collect();
    names.sort();
    // The worst tile of every picture.
    let mut worst: Vec<(u32, String, usize, usize)> = Vec::new();
    let mut size = String::new();
    let (mut inside, mut edge) = (Tally::default(), Tally::default());
    let tell = |size: &str, inside: &Tally, edge: &Tally| {
        println!("{size} pixels per unit");
        inside.tell("inside");
        edge.tell("outline");
    };
    for n in &names {
        let (Some(a), Some(b)) = (load(&Path::new(old).join(n)), load(&Path::new(new).join(n))) else { continue };
        if (a.w, a.h) != (b.w, b.h) {
            println!("{n}: not the same size");
            continue;
        }
        if n[..3] != size {
            if !size.is_empty() {
                tell(&size, &inside, &edge);
            }
            (inside, edge) = Default::default();
            size = n[..3].to_string();
        }
        let mut tiles = vec![0u32; a.w.div_ceil(TILE) * a.h.div_ceil(TILE)];
        for (i, (&p, &q)) in a.px.iter().zip(&b.px).enumerate() {
            if p[3] == 0 && q[3] == 0 {
                continue;
            }
            if p[3] == 255 && q[3] == 255 { inside.add(p, q) } else { edge.add(p, q) }
            let d = apart(p, q).iter().map(|&v| v as u32 * v as u32).sum::<u32>();
            tiles[i / a.w / TILE * a.w.div_ceil(TILE) + i % a.w / TILE] += d;
        }
        let (i, &d) = tiles.iter().enumerate().max_by_key(|t| t.1).unwrap();
        worst.push((d, n.clone(), i % a.w.div_ceil(TILE) * TILE, i / a.w.div_ceil(TILE) * TILE));
    }
    tell(&size, &inside, &edge);
    worst.sort_by(|a, b| b.0.cmp(&a.0));
    worst.truncate(12);
    // Each place: old, new, eight times the difference, on a middle grey.
    const SEE: usize = TILE + 16;
    const BIG: usize = 9;
    let (cw, ch) = ((SEE * BIG + 4) * 3 + 12, SEE * BIG + 8);
    let cols = 2;
    let (w, h) = (cw * cols, ch * worst.len().div_ceil(cols));
    let mut px = vec![[255u8; 3]; w * h];
    for (k, (d, n, x, y)) in worst.iter().enumerate() {
        println!("  {}: {n} at {x},{y} ({d})", k + 1);
        let (a, b) = (load(&Path::new(old).join(n)).unwrap(), load(&Path::new(new).join(n)).unwrap());
        for j in 0..SEE * BIG {
            for i in 0..SEE * BIG {
                let (u, v) = ((x + i / BIG).wrapping_sub(8), (y + j / BIG).wrapping_sub(8));
                let at = |c: &Canvas| if u < c.w && v < c.h { c.px[v * c.w + u] } else { [0; 4] };
                let on = |p: [u8; 4]| -> [u8; 3] { std::array::from_fn(|q| (p[q] as u32 + 120 * (255 - p[3] as u32) / 255).min(255) as u8) };
                let d = apart(at(&a), at(&b));
                let three = [on(at(&a)), on(at(&b)), std::array::from_fn(|q| (d[q].max(d[3] / 2) as u32 * 8).min(255) as u8)];
                for (s, c) in three.into_iter().enumerate() {
                    px[(k / cols * ch + j) * w + k % cols * cw + s * (SEE * BIG + 4) + i] = c;
                }
            }
        }
    }
    save(Path::new(out), w, h, px.as_flattened());
    println!("{out}  {w}x{h}");
}
