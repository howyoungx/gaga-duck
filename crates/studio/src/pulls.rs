//! How does flesh look that is drawn out?
//!
//!   studio pulls [SPOT] [far=30,60,90] [free=0.10] [ways=right,up,left,down] [yaw=0] [feel=1] [mood=70] [zoom=3] [size=1]
//!              [out=shots/pulls.png]
//!                                     a cheek, the belly, a wing (as `spot` names them), held so many pixels away (at 100%): a
//!                                     row for every distance, then one for every moment (seconds) after it was let go from
//!                                     the last of them; a column for every way (also up-left and the like)
use crate::Sheet;
use gaga_core::acts::{Act, Ctx, Flow};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::look;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::util::Now;

/// It stands there and does nothing at all.
struct Stand(f32);
impl Act for Stand {
    fn name(&self) -> &'static str {
        "stand"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        (c.pose.life, c.pose.curious, c.pose.yaw) = (0.0, 0.0, self.0);
        Flow::Stay
    }
}

/// From there towards a point inside until the shape is met.
fn onto(shape: fn(Vec3) -> f32, from: [f32; 3], to: [f32; 3]) -> Vec3 {
    let (mut p, to) = (Vec3::from(from), Vec3::from(to));
    let way = (to - p).normalize();
    for _ in 0..200 {
        p += way * shape(p) * 0.8;
    }
    p
}

fn spot(name: &str) -> Option<Vec3> {
    let ([_, cheek], hip, neck, eye) = (look::CHEEK, look::HIP.y, look::NECK.y, look::EYE[1]);
    Some(match name {
        "cheek" => onto(look::skin, [1.4, cheek, 1.0], [0.15, cheek, 0.1]),
        "cheek2" => onto(look::skin, [-1.4, cheek, 1.0], [-0.15, cheek, 0.1]),
        "belly" => onto(look::skin, [0.1, hip + 0.24, 2.0], [0.0, hip + 0.24, 0.0]),
        "head" => onto(look::skin, [0.05, neck + 2.0, 0.8], [0.0, neck + 0.4, 0.0]),
        "brow" => onto(look::skin, [0.1, eye + 0.28, 2.0], [0.0, eye, 0.0]),
        "side" => onto(look::skin, [1.5, hip + 0.05, 1.0], [0.0, hip + 0.05, 0.0]),
        "back" => onto(look::skin, [0.5, neck - 0.1, -2.0], [0.0, neck - 0.2, 0.0]),
        "butt" => onto(look::skin, [0.3, hip + 0.1, -2.0], [0.0, hip + 0.1, 0.0]),
        "wing" => onto(look::wing, [2.0, 0.44, 0.8], look::NODES[7].0.to_array()),
        "foot" => onto(look::foot, [0.29, 0.6, 1.2], look::NODES[9].0.to_array()),
        "beak" => onto(look::beak_top, [0.03, 1.3, 3.0], look::NODES[11].0.to_array()),
        "tuft" => onto(look::tuft, [0.0, 2.2, 1.0], look::CURL[6].0.to_array()),
        _ => return None,
    })
}

pub fn pulls(args: &[String]) {
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let num = |k: &str, d: f32| get(k, &d.to_string()).parse::<f32>().unwrap_or(d);
    let all = |k: &str, d: &str| get(k, d).split(',').filter_map(|f| f.parse().ok()).collect::<Vec<f32>>();
    let name = args.iter().find(|a| !a.contains('=')).map_or("cheek", |a| a.as_str());
    let Some(rest) = spot(name) else {
        println!("spots: cheek cheek2 belly head brow side back butt wing foot beak tuft");
        return;
    };
    let (zoom, yaw) = (num("zoom", 3.0), num("yaw", 0.0));
    let (far, free, ways) = (all("far", "30,60,90"), all("free", ""), get("ways", "right,up,left,down"));
    let ways: Vec<&str> = ways.split(',').collect();
    let now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
    // The duck and the room around it: left, right, above its feet, below.
    let room = [1.35, 1.35, 2.35, 0.25].map(|r| (r * zoom * 100.0) as i32);
    let (cw, ch) = (room[0] + room[1], room[2] + room[3]);
    let rows = far.iter().map(|f| (*f, None)).chain(free.iter().map(|t| (*far.last().unwrap_or(&60.0), Some(*t))));
    let mut s = Sheet::new(cw as usize * ways.len(), ch as usize * (far.len() + free.len()), [226, 232, 238]);
    for (j, (far, free)) in rows.enumerate() {
        for (i, way) in ways.iter().enumerate() {
            let to = |one: &str, other: &str| way.contains(one) as i32 as f32 - way.contains(other) as i32 as f32;
            let way = Vec2::new(to("right", "left"), to("down", "up")).normalize_or(Vec2::Y);
            let mut pet = Pet::new(7, now);
            pet.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0 * zoom, h: 900.0 * zoom, scale: zoom }];
            pet.spot = Vec2::new(800.0, 600.0) * zoom;
            pet.settings.size = num("size", 1.0) as u8;
            pet.settings.talk = false;
            pet.mood.set(num("mood", 70.0));
            pet.feel(num("feel", 1.0) as u8);
            pet.come_home();
            let home = pet.spot;
            pet.play(Box::new(Stand(yaw)), 0.0);
            let mut t = 0.0;
            let mut run = |pet: &mut Pet, secs: f32| (0..(secs * 60.0).round() as usize).for_each(|_| {
                t += 1.0 / 60.0;
                pet.tick(1.0 / 60.0, now.later(t));
            });
            run(&mut pet, 1.0);
            pet.frame();
            let from = pet.where_is(rest);
            if !pet.pointer(Pointer::Down(from)) {
                println!("{name} cannot be seen from there");
                return;
            }
            let n = (far / 400.0 * 60.0).ceil().max(1.0);
            for k in 1..=n as usize {
                pet.pointer(Pointer::Move(from + way * (far * zoom * k as f32 / n)));
                run(&mut pet, 1.01 / 60.0);
            }
            run(&mut pet, 0.6);
            println!("{far:3.0} pixels {:5}: {}, the spot has gone {:.0}", ways[i], pet.doing(), (pet.where_is(rest) - from).length() / zoom);
            if let Some(secs) = free {
                pet.pointer(Pointer::Up(from + way * (far * zoom)));
                run(&mut pet, secs);
            }
            let f = pet.frame();
            let (x, y) = (i as i32 * cw, j as i32 * ch);
            let (dx, dy) = (x + room[0] - home.x as i32 + f.x, y + room[2] - home.y as i32 + f.y);
            let clip = [x, y, x + cw - 2, y + ch - 2];
            s.lay(f.body, dx, dy, clip);
            s.lay(f.air, dx, dy, clip);
        }
    }
    s.save(&get("out", "shots/pulls.png"));
}
