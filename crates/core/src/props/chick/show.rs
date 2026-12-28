//! The two on the turntable. `studio act show with=chick` is a tour of six seconds; one thing at a time:
//! chick:turn, chick:walk (at three speeds), chick:poses (nine each second, three seconds), chick:moves, chick:rope.
use super::{Chick, Eyes, BOW, HOP, PECKED, SNEEZE};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::bump;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The stage has three floors, so that many things can be seen at once.
const FLOORS: [f32; 3] = [-0.36, 0.64, 1.62];

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    match with {
        "turn" => Box::new(|rig, cam, t| turn(rig, cam, 0.0, t)),
        "walk" => Box::new(|rig, cam, t| {
            for (y, speed) in FLOORS.into_iter().zip([0.4, 1.2, 3.0]) {
                walk(rig, cam, y, t, speed);
            }
        }),
        "poses" => Box::new(poses),
        "moves" => Box::new(|rig, cam, t| moves(rig, cam, 0.0, t)),
        "rope" => Box::new(|rig, cam, t| rope(rig, cam, 0.0, t)),
        _ => Box::new(|rig, cam, t| {
            turn(rig, cam, FLOORS[2], t);
            moves(rig, cam, FLOORS[1], t);
            if t % 6.0 < 3.0 { rope(rig, cam, FLOORS[0], t) } else { walk(rig, cam, FLOORS[0], t, 1.2) }
        }),
    }
}

/// The first on the left, the second on the right, turned to each other a little.
fn both(y: f32, apart: f32) -> [Chick; 2] {
    [0, 1].map(|who| {
        let side = who as f32 * 2.0 - 1.0;
        Chick { at: Vec3::new(side * apart, y, 0.0), yaw: -0.3 * side, ..Chick::new(who) }
    })
}

fn turn(rig: &mut Rig, cam: &Cam, y: f32, t: f32) {
    for c in both(y, 0.6) {
        Chick { yaw: t * TAU / 6.0, ..c }.draw(rig, cam);
    }
}

fn walk(rig: &mut Rig, cam: &Cam, y: f32, t: f32, speed: f32) {
    let [a, b] = both(y, 0.6);
    Chick { yaw: 1.15, ..a }.run(t, speed).draw(rig, cam);
    Chick { yaw: 0.0, ..b }.run(t, speed).draw(rig, cam);
}

fn moves(rig: &mut Rig, cam: &Cam, y: f32, t: f32) {
    type Move = fn(Chick, f32) -> Chick;
    // The first ones are what the tour has time for.
    let all: [(Move, f32); 8] = [
        (|c, t| c.sneeze(t), SNEEZE),
        (|c, t| c.bow(t), BOW),
        (|c, t| Chick { squash: 1.0 - 0.65 * bump(t / 0.7), ..c }, 0.7),
        (|c, t| Chick { wide: 1.0, beak: 0.7, wing: [0.9; 2], ..c.hop(t) }, HOP),
        (|c, t| c.cheer(t), 1.6),
        (|c, t| c.dizzy(t), 2.0),
        (|c, t| c.peck(t), PECKED),
        (|c, t| Chick { look: Vec2::from_angle(t * TAU), ..c }, 1.0),
    ];
    let mut t = t % all.iter().map(|m| m.1).sum::<f32>();
    let mut i = 0;
    while t >= all[i].1 {
        t -= all[i].1;
        i += 1;
    }
    for c in both(y, 0.6) {
        all[i].0(c, t).draw(rig, cam);
    }
}

fn rope(rig: &mut Rig, cam: &Cam, y: f32, t: f32) {
    let angle = t * TAU;
    let [a, b] = both(y, 1.05);
    let (a, b) = (a.swing(0, angle), b.swing(1, angle));
    a.draw(rig, cam);
    b.draw(rig, cam);
    let (from, to) = (a.tip(0), b.tip(1));
    let middle = Vec3::new(0.0, y + 0.44 * (1.0 - angle.cos()) + 0.03, -0.5 * angle.sin());
    let line: Vec<Vec3> = (0..=20).map(|i| {
        let k = i as f32 / 20.0;
        let ends = from.lerp(to, k);
        let w = (k * PI).sin().max(0.0).powf(0.8);
        Vec3::new(ends.x, ends.y + (middle.y - ends.y) * w, ends.z + (middle.z - ends.z) * w)
    }).collect();
    rig.add(&Mesh::tube(&line, &|_| 0.022, 6, &|_| hex(crate::props::rope::RED)), &Affine3A::IDENTITY, Paint::SATIN, cam);
}

fn poses(rig: &mut Rig, cam: &Cam, t: f32) {
    let (a, b) = (Chick::new(0), Chick::new(1));
    let all = [
        // Faces.
        Chick { look: Vec2::new(1.0, 0.4), ..a },
        Chick { blink: 0.5, ..b },
        Chick { blink: 1.0, ..a },
        Chick { wide: 1.0, beak: 0.6, ..b },
        Chick { beak: 1.0, yaw: 0.8, ..a },
        Chick { eyes: Eyes::Laughing, beak: 0.8, ..b },
        Chick { eyes: Eyes::Squeezed, ..a },
        Chick { eyes: Eyes::Dizzy(t * 6.0), ..b },
        Chick { look: Vec2::new(-0.6, -1.0), ..a },
        // Wings and feet.
        Chick { wing: [1.0; 2], ..a },
        Chick { wing: [2.0; 2], ..b },
        Chick { wing: [1.0; 2], reach: [0.9; 2], yaw: 0.5, ..a },
        Chick { wing: [0.9; 2], reach: [-0.9; 2], yaw: 0.9, ..b },
        Chick { wing: [1.8, 0.4], reach: [0.0, 0.6], ..a },
        Chick { stride: 1.0, step: PI / 2.0, ..b },
        Chick { stride: 1.0, step: 0.0, yaw: 1.3, ..a },
        Chick { stride: 1.0, step: PI, yaw: 2.4, ..b },
        Chick { yaw: PI, ..a },
        // Pressed, drawn long, leaning and lying about.
        Chick { squash: 0.35, ..a },
        Chick { squash: 0.55, eyes: Eyes::Squeezed, ..b },
        Chick { squash: 1.3, wide: 0.6, ..a },
        Chick { roll: 0.4, ..b },
        Chick { pitch: 0.6, yaw: 0.7, ..a },
        Chick { roll: PI / 2.0, eyes: Eyes::Dizzy(0.0), ..b },
        Chick { pitch: 1.5, yaw: 0.9, ..a },
        Chick { pitch: -1.5, yaw: 0.7, eyes: Eyes::Dizzy(1.0), ..b },
        Chick { roll: PI, ..a },
    ];
    for (i, c) in all.iter().skip(t as usize % 3 * 9).take(9).enumerate() {
        Chick { at: Vec3::new((i % 3) as f32 - 1.0, FLOORS[2 - i / 3], 0.0), ..*c }.draw(rig, cam);
    }
}
