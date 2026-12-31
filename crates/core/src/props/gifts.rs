//! Things 24 to 31: what guests have left here. Only to remember them by: small, a little worn, and worth nothing.
use super::line::Line;
use super::toys::{self, bent, closed, disc, lathe, moved, plate, round_rect};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// They have names, and can be put into its corner.
pub const READY: bool = crate::town::READY;
/// As the menu calls them, in the order of town/words.rs, `GIFTS`.
pub const NAMES: [&str; 8] = ["一截胶带", "纽扣", "半块饼干", "橡皮", "回形针", "邮票", "小铃铛", "一只袜子"];

type Made = (Vec<Mesh>, Line);
thread_local!(static MADE: [OnceCell<Made>; 8] = const { [const { OnceCell::new() }; 8] });
/// And how many of its pieces have a line around them, the first ones: what is only stuck onto another one has none.
const MAKES: [(fn() -> Vec<Mesh>, usize); 8] = [(tape, 3), (button, 3), (cookie, 2), (eraser, 2), (clip, 1), (stamp, 1), (bell, 6), (sock, 2)];

/// Thing 24 + k on its foot at `place`, within 0.30 each way.
pub fn draw(k: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let k = k % 8;
    MADE.with(|all| {
        let (parts, line) = all[k].get_or_init(|| {
            let (make, lined) = MAKES[k];
            let parts = make();
            let line = Line::around(&parts.iter().take(lined).collect::<Vec<_>>());
            (parts, line)
        });
        let paint = [Paint::GLOSSY, Paint::SATIN, Paint::SOFT, Paint::SOFT, Paint::GLOSSY, Paint::SOFT, Paint::GLOSSY, Paint::SOFT][k].clone();
        toys::add(rig, parts, place, paint, cam);
        line.draw(rig, place, Vec3::ONE, cam);
    });
}

fn line(all: &[(f32, f32)]) -> Vec<Vec2> {
    all.iter().map(|p| vec2(p.0, p.1)).collect()
}
/// A flat piece at a place. (Its edge is hardly rounded: where it is cut finer than that, it would fold over.)
fn piece(cut: &[Vec2], half: f32, rgb: u32, at: Vec3) -> Mesh {
    moved(plate(cut, half, half.min(0.004), hex(rgb)), at, Quat::IDENTITY)
}
/// Turned on a wheel, and then with its axis towards us.
fn wheel(all: &[(f32, f32)], rgb: u32, at: Vec3) -> Mesh {
    moved(lathe(&line(all), 28, &|_| hex(rgb)), at, Quat::from_rotation_x(FRAC_PI_2))
}
/// Leans back a little on its lower edge.
fn leaning(all: Vec<Mesh>, x: f32, z: f32) -> Vec<Mesh> {
    all.into_iter().map(|m| moved(m, Vec3::ZERO, Quat::from_rotation_x(x) * Quat::from_rotation_z(z))).collect()
}

/// Nearly used up, and its end hangs out.
#[optimize(size)]
fn tape() -> Vec<Mesh> {
    let mid = vec3(-0.01, 0.125, 0.0);
    vec![
        wheel(&[(0.076, -0.045), (0.120, -0.045), (0.124, -0.035), (0.124, 0.035), (0.120, 0.045), (0.076, 0.045)], 0xF2C467, mid),
        wheel(&[(0.076, 0.047), (0.060, 0.047), (0.060, -0.047), (0.076, -0.047), (0.078, -0.044), (0.078, 0.044), (0.076, 0.047)], 0xC98B52, mid),
        moved(plate(&line(&[(-0.040, 0.0), (0.040, 0.0), (0.040, 0.105), (0.026, 0.092), (0.013, 0.105), (0.0, 0.092), (-0.013, 0.105), (-0.026, 0.092), (-0.040, 0.105)]), 0.004, 0.002, hex(0xFFDD94)), mid + vec3(0.121, 0.0, 0.0), Quat::from_rotation_z(-0.35) * Quat::from_rotation_y(0.95) * Quat::from_rotation_z(PI)),
    ]
}
#[optimize(size)]
fn button() -> Vec<Mesh> {
    let mid = vec3(0.0, 0.133, 0.0);
    let mut all = vec![
        wheel(&[(0.0, -0.020), (0.120, -0.020), (0.132, -0.008), (0.132, 0.012), (0.122, 0.024), (0.106, 0.024), (0.096, 0.012), (0.0, 0.012)], 0xE9695A, mid),
    ];
    // One stitch is still in it, and an end of thread.
    let (a, b) = (Vec2::from_angle(0.9) * 0.040, Vec2::from_angle(0.9 + PI) * 0.040);
    all.push(Mesh::tube(&bent(&[mid + a.extend(0.012), mid + vec3(0.0, 0.0, 0.026), mid + b.extend(0.012)], 5), &|_| 0.008, 6, &|_| hex(0xFFF3DC)));
    all.push(Mesh::tube(&bent(&[mid + a.extend(0.014), mid + vec3(0.075, 0.075, 0.035), mid + vec3(0.150, 0.045, 0.030), mid + vec3(0.135, -0.02, 0.030)], 6), &|_| 0.007, 6, &|_| hex(0xFFF3DC)));
    for i in 0..4 {
        let p = Vec2::from_angle(i as f32 * FRAC_PI_2 + 0.9) * 0.040;
        all.push(piece(&disc(0.016, 12), 0.003, 0x7E2A22, mid + p.extend(0.013)));
    }
    leaning(all, -0.16, 0.0)
}
/// The other half has been eaten on the way.
#[optimize(size)]
fn cookie() -> Vec<Mesh> {
    // Flat on the ground lies its round side; above it is bitten.
    let mut cut: Vec<Vec2> = (0..=20).map(|i| Vec2::from_angle(PI * (1.0 + i as f32 / 20.0)) * vec2(0.150, 0.150)).collect();
    for (mid, r) in [(0.100, 0.048), (0.008, 0.050), (-0.088, 0.055)] {
        cut.extend((1..6).map(|i| vec2(mid, 0.012) + Vec2::from_angle(-PI * i as f32 / 6.0) * vec2(r, 0.040)));
    }
    let up = Vec3::Y * 0.152;
    let mut all = vec![piece(&cut, 0.030, 0xE7B26C, up), piece(&disc(0.017, 7), 0.012, 0xDDA35E, vec3(0.165, 0.014, 0.05))];
    for (x, y, r) in [(-0.085, -0.055, 0.020), (0.0, -0.095, 0.022), (0.075, -0.060, 0.019), (-0.020, -0.050, 0.014), (0.045, -0.118, 0.013), (0.112, -0.030, 0.012)] {
        all.push(piece(&disc(r, 10), 0.008, 0x70401F, up + vec3(x, y, 0.031)));
    }
    leaning(all, -0.10, 0.10)
}
/// Its corner is round by now.
#[optimize(size)]
fn eraser() -> Vec<Mesh> {
    let cut = closed(&line(&[(-0.150, 0.0), (0.0, -0.002), (0.148, 0.0), (0.150, 0.060), (0.150, 0.122), (0.0, 0.124), (-0.085, 0.120), (-0.142, 0.075)]), 4);
    let sleeve = round_rect(vec2(0.088, 0.066), 0.006, 1);
    let all = vec![
        piece(&cut, 0.050, 0xFFF6F2, Vec3::ZERO),
        piece(&sleeve, 0.056, 0x5C9FD6, vec3(0.068, 0.061, 0.0)),
        piece(&round_rect(vec2(0.088, 0.018), 0.003, 1), 0.058, 0xFFFFFF, vec3(0.068, 0.061, 0.0)),
        piece(&disc(0.010, 7), 0.008, 0x9A8F92, vec3(-0.165, 0.009, 0.05)),
        piece(&disc(0.008, 7), 0.007, 0x9A8F92, vec3(-0.120, 0.008, 0.075)),
        piece(&closed(&line(&[(-0.136, 0.076), (-0.120, 0.055), (-0.088, 0.112), (-0.092, 0.119)]), 3), 0.0505, 0xB9AEB2, Vec3::ZERO),
    ];
    all.into_iter().map(|m| moved(m, Vec3::Y * 0.004, Quat::from_rotation_y(-0.30) * Quat::from_rotation_z(0.10))).collect()
}
#[optimize(size)]
fn clip() -> Vec<Mesh> {
    let p = [(0.030, 0.075), (0.030, 0.205), (0.0, 0.232), (-0.032, 0.205), (-0.032, 0.060), (0.010, 0.022), (0.066, 0.060), (0.066, 0.235), (0.015, 0.282), (-0.066, 0.235), (-0.066, 0.110)];
    let way = bent(&p.map(|p| vec3(p.0 * 1.25, p.1, 0.004 * (p.0 * 40.0).sin())), 6);
    leaning(vec![Mesh::tube(&way, &|_| 0.0135, 8, &|_| hex(0x4FA9D8))], -0.12, -0.16)
}
/// A picture of somebody white with an orange beak. It denies that.
#[optimize(size)]
fn stamp() -> Vec<Mesh> {
    let (w, h) = (0.120, 0.142);
    let mut cut = Vec::new();
    // Teeth all around: 8 to a side, against the clock.
    for (a, b) in [(vec2(w, -h), vec2(w, h)), (vec2(w, h), vec2(-w, h)), (vec2(-w, h), vec2(-w, -h)), (vec2(-w, -h), vec2(w, -h))] {
        let out = (b - a).normalize();
        let out = vec2(out.y, -out.x);
        for i in 0..32 {
            let t = i as f32 / 32.0;
            cut.push(a.lerp(b, t) - out * 0.013 * (0.5 - 0.5 * (t * 8.0 * TAU).cos()));
        }
    }
    let mid = vec3(0.0, h, 0.0);
    let all = vec![
        piece(&cut, 0.007, 0xFFFAEF, mid),
        piece(&round_rect(vec2(0.092, 0.114), 0.008, 2), 0.008, 0x8FD0C8, mid),
        piece(&closed(&line(&[(0.0, -0.092), (0.058, -0.070), (0.056, -0.010), (0.034, 0.055), (0.0, 0.076), (-0.034, 0.055), (-0.056, -0.010), (-0.058, -0.070)]), 4), 0.010, 0xFFFFFF, mid),
        piece(&closed(&line(&[(0.0, 0.008), (0.022, 0.020), (0.0, 0.032), (-0.022, 0.020)]), 3), 0.013, 0xF59A32, mid),
        piece(&disc(0.0065, 8), 0.012, 0x3A2A22, mid + vec3(0.019, 0.044, 0.0)),
        piece(&disc(0.0065, 8), 0.012, 0x3A2A22, mid + vec3(-0.019, 0.044, 0.0)),
        // It has been stamped: across its belly.
        moved(plate(&round_rect(vec2(0.055, 0.005), 0.004, 1), 0.011, 0.002, hex(0xD4604E)), mid + vec3(0.050, -0.060, 0.0), Quat::from_rotation_z(0.5)),
        moved(plate(&round_rect(vec2(0.055, 0.005), 0.004, 1), 0.011, 0.002, hex(0xD4604E)), mid + vec3(0.042, -0.080, 0.0), Quat::from_rotation_z(0.5)),
    ];
    leaning(all, -0.14, -0.07)
}
#[optimize(size)]
fn bell() -> Vec<Mesh> {
    let gold = |i: usize| if (4..=6).contains(&i) { hex(0xD99A2B) } else { hex(0xFFCB45) };
    let up = |y: f32| vec3(0.0, y, 0.0);
    let bow = |m: f32| moved(plate(&closed(&line(&[(0.0, -0.012), (0.045, -0.034), (0.080, -0.022), (0.085, 0.022), (0.050, 0.040), (0.0, 0.012)]), 3), 0.014, 0.010, hex(0xE8574A)), vec3(0.0, 0.236, 0.045), Quat::from_rotation_y(if m > 0.0 { 0.0 } else { PI }) * Quat::from_rotation_z(0.10));
    vec![
        lathe(&line(&[(0.0, 0.028), (0.100, 0.028), (0.128, 0.032), (0.134, 0.046), (0.122, 0.060), (0.110, 0.072), (0.104, 0.084), (0.098, 0.130), (0.082, 0.182), (0.050, 0.214), (0.0, 0.224)]), 28, &gold),
        Mesh::carve(&|p: Vec3| p.distance(up(0.026)) - 0.028, up(0.026), Vec3::splat(0.028), 5, 0.01, &|_, _| hex(0x8E5B1E)),
        Mesh::tube(&(0..=14).map(|i| up(0.246) + Vec2::from_angle(i as f32 / 14.0 * TAU).extend(0.0) * 0.026).collect::<Vec<_>>(), &|_| 0.009, 8, &|_| hex(0xD99A2B)),
        bow(1.0),
        bow(-1.0),
        moved(plate(&disc(0.018, 12), 0.018, 0.012, shaded(hex(0xE8574A), 0.8)), vec3(0.0, 0.236, 0.050), Quat::IDENTITY),
    ]
}
/// "另一只他穿走了。"
#[optimize(size)]
fn sock() -> Vec<Mesh> {
    let foot = closed(&line(&[(-0.050, 0.262), (0.045, 0.262), (0.046, 0.160), (0.062, 0.104), (0.128, 0.084), (0.152, 0.040), (0.120, 0.004), (0.020, 0.002), (-0.046, 0.024), (-0.060, 0.090), (-0.050, 0.170)].map(|p| (-p.0 + 0.03, p.1))), 4);
    let mut all = vec![piece(&foot, 0.036, 0xFFF4E2, Vec3::ZERO)];
    let x = 0.030;
    all.push(piece(&round_rect(vec2(0.060, 0.024), 0.016, 3), 0.044, 0xF0705C, vec3(x, 0.272, 0.0)));
    for (y, c) in [(0.222, 0x6FB7D8), (0.186, 0xF7B53C), (0.150, 0x6FB7D8)] {
        all.push(piece(&round_rect(vec2(0.0500, 0.010), 0.004, 1), 0.038, c, vec3(x + 0.001, y, 0.0)));
    }
    // A patch on its heel, and its toe looks out.
    all.push(piece(&closed(&line(&[(0.086, 0.034), (0.087, 0.076), (0.066, 0.086), (0.044, 0.056), (0.052, 0.018)]), 3), 0.038, 0xF0705C, Vec3::ZERO));
    all.push(piece(&closed(&line(&[(-0.072, 0.012), (-0.078, 0.048), (-0.092, 0.074), (-0.114, 0.040), (-0.092, 0.012)]), 3), 0.038, 0xF7B53C, Vec3::ZERO));
    all.push(piece(&disc(0.012, 10), 0.040, 0x6B4A38, vec3(-0.094, 0.042, 0.0)));
    leaning(all, -0.08, 0.05)
}

/// For the turntable of acts/show.rs: all of them, or one by its number.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (one, small) = (with.parse::<usize>().ok(), with == "small");
    Box::new(move |rig, cam, t| {
        let turn = Quat::from_rotation_y((t * 0.9).sin() * 0.9);
        for k in (0..8).filter(|k| one.is_none_or(|o| o == *k)) {
            let at = if small { vec3((k % 4) as f32 * 0.42 - 0.63, 0.75 - (k / 4) as f32 * 0.45, 0.0) } else if one.is_some() { vec3(0.0, 0.2, 0.0) } else { vec3((k % 4) as f32 * 1.05 - 1.55, 1.45 - (k / 4) as f32 * 1.1, 0.0) };
            draw(k, rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(if small { 1.0 } else if one.is_some() { 5.0 } else { 2.9 }), turn, at), cam);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// They all fit on the shelf, and none of them costs much.
    #[test]
    fn each_is_small_and_stands_on_its_foot() {
        for (k, (make, _)) in MAKES.iter().enumerate() {
            let all: Vec<Vec3> = make().iter().flat_map(|m| m.pos.clone()).collect();
            let (lo, hi) = all.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            let n: usize = make().iter().map(|m| m.idx.len() / 3).sum();
            println!("{}: {lo:.2} {hi:.2} {n}", NAMES[k]);
            assert!(lo.y > -0.04 && hi.y < 0.33 && lo.x > -0.20 && hi.x < 0.20 && n < 4000, "{}: {lo:.2} {hi:.2} {n}", NAMES[k]);
        }
    }
}
