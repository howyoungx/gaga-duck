//! studio ages [DIR]: the row on the page (site/ages.js): an egg, a ball of fluff, all feet, grown up, a year later. Each of them is as large as
//! it is beside the others, and thinks nothing of the one before it. DIR/0.png to 4.png are see-through, DIR/all.png is the row.
//! `tools/ages.sh` makes site/img/age-0.webp to age-4.webp of them.
use crate::Sheet;
use gaga_core::canvas::Canvas;
use gaga_core::glam::{vec3, Affine3A, Quat, Vec3};
use gaga_core::mesh::Mesh;
use gaga_core::mien;
use gaga_core::png;
use gaga_core::pose::{Pose, LIMP};
use gaga_core::props::egg;
use gaga_core::raster::{hex, Raster};
use gaga_core::rig::{Cam, Hook, Paint, Rig, TILT};
use gaga_core::shape::{ellipsoid, smin, sphere};
use gaga_core::soft::Soft;

/// Pixels per duck unit.
const UNIT: f32 = 200.0;
/// How large they are: the hatchling and the half grown one in the middle of their time (grow/body.rs).
const SIZE: [f32; 5] = [0.58, 0.70, 0.84, 1.0, 1.0];

fn wings(p: &mut Pose, raise: f32, swing: f32) {
    p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (raise, swing));
}

/// How each of them stands there.
fn pose(age: usize) -> Pose {
    let mut p = Pose { life: 0.0, curious: 0.0, ..Pose::default() };
    match age {
        // Looks down on an egg. It has been out of one since yesterday.
        1 => {
            mien::SMUG.looking(-0.9, -0.75).put(&mut p);
            p.head = vec3(-0.04, -0.34, -0.06);
            wings(&mut p, 0.97, -0.35);
            p.squash = 1.04;
            (p.swell.young, p.swell.tail, p.swell.tuft) = (1.0, -0.45, -0.50);
            (p.swell.wing, p.swell.foot) = ([-0.35; 2], [-0.10; 2]);
            p.crane.y = -0.04;
            p.face.eye.iter_mut().for_each(|e| e.size *= 1.12);
        }
        // It is the tallest so far, and shows how much: up on its toes.
        2 => {
            mien::KEEN.looking(-0.8, -0.8).put(&mut p);
            p.head = vec3(0.10, -0.30, 0.10);
            wings(&mut p, 0.35, -0.6);
            p.squash = 1.07;
            (p.swell.young, p.swell.tail, p.swell.tuft) = (0.12, -0.10, -0.05);
            (p.swell.wing, p.swell.foot) = ([-0.09; 2], [0.30; 2]);
            p.crane.y = 0.06;
            p.tuft = LIMP * 0.55;
            p.foot[0].yaw = 0.45;
            p.foot[1].yaw = 0.45;
        }
        3 => {
            mien::SMUG.looking(-1.0, -0.5).put(&mut p);
            p.head = vec3(0.10, -0.26, 0.08);
            wings(&mut p, 0.80, -0.35);
            p.squash = 1.03;
        }
        // It keeps a wing on its brother and an eye on nobody.
        _ => {
            mien::SMUG.looking(0.55, 0.5).put(&mut p);
            p.head = vec3(0.14, 0.12, -0.10);
            p.wing[0].raise = 1.12;
            p.wing[1].raise = 0.80;
            p.wing[1].swing = -0.35;
            p.squash = 1.03;
        }
    }
    p
}

/// What it has made of its own down and calls its brother: two paper eyes, one of them not quite straight.
fn brother(rig: &mut Rig, cam: &Cam) {
    const R: f32 = 0.27;
    let tufts: Vec<(Vec3, f32)> = (0..34)
        .map(|i| {
            let (y, turn) = (1.0 - (i as f32 + 0.5) / 17.0, i as f32 * 2.399_963);
            let (r, odd) = ((1.0 - y * y).sqrt(), (i * 7 % 5) as f32 / 5.0);
            (vec3(turn.cos() * r, y, turn.sin() * r) * R * (0.80 + 0.10 * odd), 0.090 + 0.025 * odd)
        })
        .collect();
    let ball = |p: Vec3| tufts.iter().fold(sphere(p, Vec3::ZERO, R * 0.90), |d, (at, r)| smin(d, sphere(p, *at, *r), 0.035));
    let white = |p: Vec3, _: Vec3| hex(0xFFFBF0).lerp(hex(0xF3DFC0), (0.35 - p.y * 1.6).clamp(0.0, 1.0) * 0.6);
    let place = Affine3A::from_translation(vec3(1.19, R * 1.23, 0.10));
    rig.add(&Mesh::carve(&ball, Vec3::ZERO, Vec3::ONE * R, 40, 0.10, &white), &place, Paint::SOFT, cam);
    // (It has the curl of the family.)
    let curl: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0).map(|k| vec3(0.10 * (k * 4.4).sin() * k + 0.02, R * 0.95 + 0.20 * k - 0.11 * k * k * k, 0.0)).collect();
    rig.add(&Mesh::tube(&curl, &|k| 0.034 - 0.014 * k, 10, &|k| hex(0xFFF3E0).lerp(hex(0xF6BE95), k)), &place, Paint::SOFT, cam);
    for (x, y, tip) in [(-0.105, 0.075, 0.0), (0.115, 0.035, 0.5)] {
        let on = place * Affine3A::from_rotation_translation(Quat::from_rotation_y(x * 2.6) * Quat::from_rotation_x(-0.15) * Quat::from_rotation_z(tip), vec3(x, y, R * 1.20));
        let disc = |r: f32, c: u32| Mesh::carve(&|p: Vec3| ellipsoid(p, Vec3::ZERO, vec3(r, r, 0.022)), Vec3::ZERO, vec3(r, r, 0.022), 16, 0.05, &|_, _| hex(c));
        rig.add(&disc(0.088, 0xFFFFFF), &on, Paint::SOFT, cam);
        rig.add(&disc(0.043, 0x3A2A1E), &(on * Affine3A::from_translation(vec3(-0.016, 0.016, 0.018))), Paint::SOFT, cam);
    }
}

fn paint(rig: &mut Rig, age: usize) -> Canvas {
    let (w, h, unit) = (900, 700, UNIT * SIZE[age]);
    let mut c = Canvas::new(w, h);
    let (cam, p, still) = (Cam::new(400.0, 560.0, unit, TILT), pose(age.max(1)), Soft::default());
    rig.bend(&p, &still, &cam);
    rig.pin(&p, &still);
    match age {
        0 => egg::whole(rig, &(Affine3A::from_rotation_z(-0.07) * Affine3A::from_rotation_y(0.5)), 0.0, &cam),
        1 => {
            let on = rig.hook(Hook::Crown) * Affine3A::from_rotation_translation(Quat::from_rotation_z(0.22), vec3(-0.10, -0.06, 0.0)) * Affine3A::from_scale(Vec3::splat(0.54));
            egg::cap(rig, &on, &cam);
        }
        4 => brother(rig, &cam),
        _ => {}
    }
    rig.draw(&mut Raster::new(w, h), &mut c.px, &p, age > 0, unit);
    crop(&c)
}

/// Its feet stay as far from the lower edge as they are: they all stand on one line.
fn crop(c: &Canvas) -> Canvas {
    let on = |x: usize, y: usize| c.px[y * c.w + x][3] > 0;
    let mut rows = (0..c.h).filter(|&y| (0..c.w).any(|x| on(x, y)));
    let mut cols = (0..c.w).filter(|&x| (0..c.h).any(|y| on(x, y)));
    let (x0, y0) = (cols.next().unwrap(), rows.next().unwrap());
    let (x1, y1) = (cols.next_back().unwrap(), rows.next_back().unwrap());
    let mut o = Canvas::new(x1 - x0 + 1, y1 - y0 + 1);
    o.lay(c, -(x0 as i32), -(y0 as i32), 1.0);
    o
}

pub fn ages(dir: &str) {
    std::fs::create_dir_all(dir).expect("no such place");
    let mut rig = Rig::new();
    let all: Vec<Canvas> = (0..5).map(|age| paint(&mut rig, age)).collect();
    let (wide, high) = (all.iter().map(|c| c.w + 30).sum::<usize>() + 30, 500);
    let mut s = Sheet::new(wide, high, [251, 240, 216]);
    let mut x = 30;
    for (i, c) in all.iter().enumerate() {
        std::fs::write(format!("{dir}/{i}.png"), png::write(c)).expect("cannot write");
        println!("{i}  {:.2} x {:.2} units", c.w as f32 / UNIT, c.h as f32 / UNIT);
        s.lay(c, x, (high - 20 - c.h) as i32, [0, 0, wide as i32, high as i32]);
        x += c.w as i32 + 30;
    }
    s.save(&format!("{dir}/all.png"));
}
