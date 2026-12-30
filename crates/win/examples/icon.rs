//! Draws GAGA's icons out of the duck itself; tools/icon.sh runs it again whenever the duck looks different.
//!
//! gaga.ico is its face. nest.ico, an empty nest, stands beside the clock while it is away from home.
use gaga_core::canvas::{capsule, circle, ink, Canvas};
use gaga_core::face::Face;
use gaga_core::glam::Vec2;
use gaga_core::pose::Pose;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Rig, TILT};
use gaga_core::soft::Soft;

/// What Windows asks for: beside the clock from 100% to 300%, in lists and on the desktop.
const SIZES: [usize; 9] = [16, 20, 24, 28, 32, 40, 48, 64, 256];

/// Everything is drawn much larger first: small pictures stay clear that way.
fn big(size: usize) -> usize {
    size * (768usize).div_ceil(size)
}

fn duck(size: usize) -> Canvas {
    let n = big(size);
    // Where there are few pixels they belong to the face. The curl on its head has to fit in, too.
    let (mid, side) = if size < 40 { (1.38, 1.72) } else { (1.26, 1.96) };
    let unit = n as f32 / side;
    let pose = Pose { face: Face { smile: 0.5, blush: 0.6, ..Face::default() }, ..Pose::default() };
    let (mut rig, mut raster, mut c) = (Rig::new(), Raster::new(n, n), Canvas::new(n, n));
    let cam = Cam::new(n as f32 / 2.0, n as f32 / 2.0 + mid * unit, unit, TILT);
    rig.bend(&pose, &Soft::default(), &cam);
    rig.draw(&mut raster, &mut c.px, &pose, true, unit);
    // The lower edge cuts through its body: rounded, that looks as if it were meant.
    let (half, corner) = (n as f32 / 2.0, n as f32 * 0.22);
    for (i, p) in c.px.iter_mut().enumerate() {
        let q = Vec2::new((i % n) as f32 + 0.5 - half, (i / n) as f32 + 0.5 - half);
        let out = Vec2::new(q.x.abs() - half + corner, q.y - half + corner).max(Vec2::ZERO).length() - corner;
        let k = (0.5 - out).clamp(0.0, 1.0);
        *p = p.map(|v| (v as f32 * k) as u8);
    }
    outlined(&c, n as f32 / size as f32 * (size as f32 / 40.0).clamp(0.8, 3.0))
}

/// With a line around it, so wide: a white duck would be lost on a white taskbar.
fn outlined(c: &Canvas, wide: f32) -> Canvas {
    const LINE: [f32; 3] = [0xB8 as f32, 0x7F as f32, 0x52 as f32];
    let around: Vec<Vec2> = (0..48).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 48.0) * wide).collect();
    let mut o = Canvas::new(c.w, c.h);
    for (i, p) in o.px.iter_mut().enumerate() {
        let (at, own) = (Vec2::new((i % c.w) as f32, (i / c.w) as f32), c.px[i]);
        let inside = |q: &Vec2| q.min_element() >= 0.0 && q.x < c.w as f32 && q.y < c.h as f32;
        let near = around.iter().map(|d| at + *d).filter(inside).map(|q| c.px[q.y as usize * c.w + q.x as usize][3]).max().unwrap_or(0);
        let k = near as f32 / 255.0 * (1.0 - own[3] as f32 / 255.0);
        *p = std::array::from_fn(|j| (own[j] as f32 + LINE.get(j).unwrap_or(&255.0) * k) as u8);
    }
    o
}

fn nest(size: usize) -> Canvas {
    const STRAW: [u32; 5] = [0xB07A40, 0x7E5228, 0xD9AC6A, 0x95642F, 0xC79352];
    let n = big(size);
    let s = n as f32;
    let mut c = Canvas::new(n, n);
    let at = |x: f32, y: f32| Vec2::new(x * s, y * s);
    let oval = |p: Vec2, w: f32, h: f32| circle(Vec2::new(p.x, p.y * w / h), w * s) * h / w;
    // Twigs lie around the hollow, a little up or down, and stick out at the sides. `turn`: 0 is the right end, a half
    // the left one; what comes before a half is in front.
    let twig = |c: &mut Canvas, i: usize, turn: f32, low: f32| {
        // Far from regular, and the same every time.
        let any = |k: f32| (i as f32 * k).fract();
        let place = |t: f32, out: f32| {
            let (sin, cos) = (t * std::f32::consts::TAU).sin_cos();
            at(0.5 + cos * (0.38 - 0.55 * low + out), 0.50 + sin * 0.13 + low * 1.5)
        };
        let long = 0.10 + 0.05 * any(0.618);
        let (a, b) = (place(turn - long, 0.05 * any(0.414)), place(turn + long, 0.05 * any(0.732)));
        let (a, b) = (a + at(0.0, 0.05 * (any(0.271) - 0.5)), b + at(0.0, 0.05 * (any(0.853) - 0.5)));
        c.shape(Vec2::ZERO, 1.5 * s, ink(STRAW[i % 5], 1.0), |p| capsule(p, a, b, 0.024 * s));
    };
    (0..9).for_each(|i| twig(&mut c, i + 1, 0.55 + 0.05 * i as f32, 0.0));
    c.shape(at(0.5, 0.52), 0.5 * s, ink(0x5A3A1C, 1.0), |p| oval(p, 0.36, 0.11));
    // It has left a feather.
    let feather = |p: Vec2, w: f32, h: f32| {
        let q = Vec2::from_angle(0.75).rotate(p - at(0.60, 0.32));
        oval(q + Vec2::new(q.y * q.y / s * 0.5, 0.0), w, h)
    };
    c.shape(Vec2::ZERO, 1.5 * s, ink(0xB87F52, 1.0), |p| feather(p, 0.098, 0.29));
    c.shape(Vec2::ZERO, 1.5 * s, ink(0xFFF8EC, 1.0), |p| feather(p, 0.076, 0.27));
    c.shape(Vec2::ZERO, 1.5 * s, ink(0xF0B27A, 1.0), |p| feather(p, 0.012, 0.31));
    // The wall in front, from below to the brim.
    c.shape(at(0.5, 0.54), 0.5 * s, ink(0x7E5228, 1.0), |p| oval(p, 0.40, 0.29).max(-oval(p + at(0.0, 0.02), 0.36, 0.11)).max(-p.y - 0.01 * s));
    for row in 0..5 {
        for k in 0..6 {
            twig(&mut c, row * 7 + k * 3 + 2, 0.03 + 0.088 * k as f32, 0.17 - 0.042 * row as f32);
        }
    }
    c
}

/// For the Mac: there an icon is a plate with round corners and some air around it, 1024 pixels in all. The duck looks out of it.
fn plate() -> Canvas {
    const ALL: usize = 1024;
    let (mid, half) = (Vec2::splat(ALL as f32 / 2.0), 412.0);
    let form = |p: Vec2| {
        // Rounder than a circle's quarter: as macOS draws them.
        let q = (p / half).abs();
        ((q.x.powi(5) + q.y.powi(5)).powf(0.2) - 1.0) * half
    };
    let mut c = Canvas::new(ALL, ALL);
    c.shape(mid + Vec2::new(0.0, 10.0), 480.0, ink(0x4A2C14, 0.22), |p| form(p) * 0.05);
    c.wash(mid, 440.0, |p| {
        let k = ((p.y / half + 1.0) * 0.5).clamp(0.0, 1.0);
        let (a, b) = ([0xFF as f32, 0xE9 as f32, 0xC4 as f32], [0xF7 as f32, 0xB4 as f32, 0x7C as f32]);
        let v = [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * k) as u32);
        (v[0] << 16 | v[1] << 8 | v[2], (0.5 - form(p)).clamp(0.0, 1.0))
    });
    let (mid, side) = (1.02, 2.10);
    let unit = 2.0 * half / side;
    let pose = Pose { face: Face { smile: 0.5, blush: 0.6, ..Face::default() }, ..Pose::default() };
    let (mut rig, mut raster, mut d) = (Rig::new(), Raster::new(ALL, ALL), Canvas::new(ALL, ALL));
    let cam = Cam::new(ALL as f32 / 2.0, ALL as f32 / 2.0 + mid * unit + 40.0, unit, TILT);
    rig.bend(&pose, &Soft::default(), &cam);
    rig.draw(&mut raster, &mut d.px, &pose, true, unit);
    // It stays within the plate.
    for (i, p) in d.px.iter_mut().enumerate() {
        let q = Vec2::new((i % ALL) as f32 + 0.5, (i / ALL) as f32 + 0.5) - ALL as f32 / 2.0;
        let k = (0.5 - form(q)).clamp(0.0, 1.0);
        *p = p.map(|v| (v as f32 * k) as u8);
    }
    c.lay(&d, 0, 0, 1.0);
    c
}

/// Makes it smaller by the mean of whole squares of pixels. The result is as icons want it: blue first, and colours
/// that do not know of the opacity.
fn shrink(c: &Canvas, size: usize) -> Vec<[u8; 4]> {
    let k = c.w / size;
    (0..size * size).map(|i| {
        let mut sum = [0usize; 4];
        for j in 0..k * k {
            let p = c.px[(i / size * k + j / k) * c.w + i % size * k + j % k];
            for q in 0..4 {
                sum[q] += p[q] as usize;
            }
        }
        let a = sum[3].max(1);
        let f = |v: usize| (v * 255 / a).min(255) as u8;
        [f(sum[2]), f(sum[1]), f(sum[0]), (sum[3] / (k * k)) as u8]
    }).collect()
}

fn png(px: &[[u8; 4]], size: usize) -> Vec<u8> {
    let mut o = Vec::new();
    let mut e = png::Encoder::new(&mut o, size as u32, size as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_compression(png::Compression::Best);
    let rgb: Vec<u8> = px.iter().flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
    o
}

/// As old as Windows: a header, the rows from below, and a mask nobody looks at since pictures have opacity.
fn bitmap(px: &[[u8; 4]], size: usize) -> Vec<u8> {
    let mut o = Vec::new();
    for v in [40, size as u32, 2 * size as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        o.extend(v.to_le_bytes());
    }
    for row in px.chunks_exact(size).rev() {
        o.extend(row.as_flattened());
    }
    o.resize(o.len() + size.div_ceil(32) * 4 * size, 0);
    o
}

fn icon(name: &str, draw: impl Fn(usize) -> Canvas) {
    let all: Vec<_> = SIZES.iter().map(|&s| {
        let px = shrink(&draw(s), s);
        (s, if s < 256 { bitmap(&px, s) } else { png(&px, s) })
    }).collect();
    let mut o = Vec::new();
    for v in [0, 1, all.len() as u16] {
        o.extend(v.to_le_bytes());
    }
    let mut at = 6 + 16 * all.len();
    for (s, data) in &all {
        // 256 does not fit into a byte: 0 stands for it.
        o.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]);
        o.extend((data.len() as u32).to_le_bytes());
        o.extend((at as u32).to_le_bytes());
        at += data.len();
    }
    all.iter().for_each(|(_, data)| o.extend(data));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res").join(name);
    std::fs::write(&path, &o).unwrap();
    println!("{name}: {} bytes", o.len());
}

fn main() {
    let c = plate();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../mac/res/icon.png"), png(&shrink(&c, c.w), c.w)).unwrap();
    icon("gaga.ico", duck);
    icon("nest.ico", nest);
}
