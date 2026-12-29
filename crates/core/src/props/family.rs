//! Are they one family? Everything it owns is drawn by itself and measured: the line around it can be seen on a white
//! desktop, no colour is stronger than that of its beak, and what is meant to be round has no corners, however large.
use super::board::{Board, Side, Stuff};
use super::bundle::{self, Card, Shine};
use super::chick::Chick;
use super::crate_box::{CrateBox, Peep};
use super::tub::{Tub, SKIRT, TUB};
use super::{foam, food, rope, souvenir};
use crate::acts::catch::treats::Treats;
use crate::canvas::Px;
use crate::pose::Pose;
use crate::raster::Raster;
use crate::rig::{Cam, Part, Rig, TILT};
use crate::soft::Soft;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Pixels per duck unit: as most people have it, and the largest there is (large, on a screen at 200%).
const USUAL: f32 = 100.0;
const LARGE: f32 = 268.0;

/// Something drawn on nothing.
struct Picture {
    w: usize,
    h: usize,
    px: Vec<Px>,
    cam: Cam,
}

type Draw<'a> = &'a dyn Fn(&mut Rig, &Cam);

impl Picture {
    /// `room`: left, right, up, down of the origin, in duck units.
    fn of(draw: Draw, room: [f32; 4], unit: f32) -> Self {
        let [left, right, up, down] = room.map(|v| (v * unit).ceil());
        let cam = Cam::new(left, up, unit, TILT);
        let (w, h) = ((left + right) as usize, (up + down) as usize);
        let (mut rig, pose) = (Rig::new(), Pose::default());
        rig.bend(&pose, &Soft::default(), &cam);
        draw(&mut rig, &cam);
        let mut px = vec![[0; 4]; w * h];
        rig.draw(&mut Raster::new(w, h), &mut px, &pose, false, unit);
        Picture { w, h, px, cam }
    }
    fn at(&self, x: i32, y: i32) -> Px {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { [0; 4] } else { self.px[y as usize * self.w + x as usize] }
    }
    fn each(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h as i32).flat_map(|y| (0..self.w as i32).map(move |x| (x, y)))
    }
    /// How much of it is there at a spot between the pixels, 0 to 1.
    fn cover(&self, p: Vec2) -> f32 {
        let q = p - 0.5;
        let (i, t) = (q.floor(), q - q.floor());
        let a = |dx: i32, dy: i32| self.at(i.x as i32 + dx, i.y as i32 + dy)[3] as f32 / 255.0;
        (a(0, 0) * (1.0 - t.x) + a(1, 0) * t.x) * (1.0 - t.y) + (a(0, 1) * (1.0 - t.x) + a(1, 1) * t.x) * t.y
    }
    /// How much of its rim can hardly be told from a white desktop: the darkest pixel less than two pixels from there
    /// has less contrast than 1.5 to 1.
    fn faint(&self) -> f32 {
        let on = |x: i32, y: i32| self.at(x, y)[3] > 127;
        let light = |x: i32, y: i32| {
            let [r, g, b, a] = self.at(x, y);
            let l = |v: u8| crate::raster::hex(v as u32 + 255 - a as u32).z;
            if a > 76 { 0.2126 * l(r) + 0.7152 * l(g) + 0.0722 * l(b) } else { 1.0 }
        };
        let near = |r: i32| (-r..=r).flat_map(move |j| (-r..=r).map(move |i| (i, j)));
        let (mut rim, mut lost) = (0, 0);
        for (x, y) in self.each().filter(|&(x, y)| on(x, y) && !near(1).all(|(i, j)| on(x + i, y + j))) {
            let dark = near(2).map(|(i, j)| light(x + i, y + j)).fold(1.0, f32::min);
            rim += 1;
            lost += (1.05 / (dark + 0.05) < 1.5) as usize;
        }
        assert!(rim > 20, "nothing was drawn");
        lost as f32 / rim as f32
    }
    /// How strong its colours are: nine tenths of all it shows are no stronger.
    fn strong(&self, of: impl Fn(i32, i32) -> bool) -> f32 {
        let mut all: Vec<f32> = self.each().filter(|&(x, y)| self.at(x, y)[3] > 250 && of(x, y)).map(|(x, y)| chroma(self.at(x, y))).collect();
        assert!(all.len() > 20, "nothing was drawn");
        all.sort_by(f32::total_cmp);
        all[all.len() * 9 / 10]
    }
    /// How far its outline is from a smooth one (pixels), seen from `mid` between two angles (0 to the right, a quarter
    /// turn up): the corners of a polygon stick out.
    fn corners(&self, mid: Vec2, from: f32, to: f32) -> f32 {
        const STEP: f32 = 0.0075;
        const WIDE: usize = 26;
        let n = ((to - from) / STEP) as usize;
        let far: Vec<f32> = (0..n).map(|i| {
            let (s, c) = (from + i as f32 * STEP).sin_cos();
            let way = Vec2::new(c, -s);
            // From outside to where half of a pixel is covered.
            let mut r = mid.length().max(self.w as f32).max(self.h as f32);
            while r > 0.0 && self.cover(mid + way * r) < 0.5 {
                r -= 0.25;
            }
            // All that is covered around there: steadier than a single step.
            r - 3.0 + 0.25 * (0..24).map(|k| self.cover(mid + way * (r - 3.0 + 0.25 * (k as f32 + 0.5)))).sum::<f32>()
        }).collect();
        // And so are a few neighbours together: they are closer to each other than pixels.
        let far: Vec<f32> = far.windows(5).map(|w| w.iter().sum::<f32>() / 5.0).collect();
        let n = far.len();
        // A parabola through what is around each spot: what is left is not smooth.
        let k = WIDE as f32;
        let (m2, m4) = (0..=2 * WIDE).map(|i| (i as f32 - k).powi(2)).fold((0.0, 0.0), |(a, b), q| (a + q, b + q * q));
        let all = 2.0 * k + 1.0;
        let off = (WIDE..n - WIDE).map(|i| {
            let near = &far[i - WIDE..=i + WIDE];
            let (s0, s2) = near.iter().enumerate().fold((0.0, 0.0), |(a, b), (j, r)| (a + r, b + r * (j as f32 - k).powi(2)));
            far[i] - (s0 * m4 - s2 * m2) / (all * m4 - m2 * m2)
        });
        let (sum, count) = off.fold((0.0, 0), |(s, n), v| (s + v * v, n + 1));
        (sum / count as f32).sqrt()
    }
}

/// How far a colour is from grey, as eyes see it (OKLCH).
fn chroma(p: Px) -> f32 {
    let [r, g, b] = [p[0], p[1], p[2]].map(|v| crate::raster::hex(v as u32).z);
    let l = (0.412_221_47 * r + 0.536_332_5 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let (a, b) = (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s);
    a.hypot(b)
}

/// Its beak, as it stands there and looks at us.
fn beak(unit: f32) -> f32 {
    let cam = Cam::new(1.2 * unit, 2.3 * unit, unit, TILT);
    let (w, h) = ((2.4 * unit) as usize, (2.6 * unit) as usize);
    let (mut rig, pose) = (Rig::new(), Pose::default());
    rig.bend(&pose, &Soft::default(), &cam);
    let own = rig.fronts(w, h, |mat, _, _| [(mat == Part::BeakTop as u8 || mat == Part::BeakLow as u8) as u8 as f32, 0.0, 0.0]);
    let mut px = vec![[0; 4]; w * h];
    rig.draw(&mut Raster::new(w, h), &mut px, &pose, true, unit);
    let p = Picture { w, h, px, cam };
    p.strong(|x, y| own[y as usize * w + x as usize][0] > 250)
}

/// Laid down as things lie on the ground when it is away: seen a little from above.
fn lies() -> Affine3A {
    Affine3A::from_quat(Quat::from_rotation_x(0.30))
}
const ROOM: [f32; 4] = [1.1, 1.1, 1.3, 1.1];

/// All that is small: its name, and how it is drawn.
fn things() -> Vec<(String, Box<dyn Fn(&mut Rig, &Cam)>)> {
    let mut all: Vec<(String, Box<dyn Fn(&mut Rig, &Cam)>)> = Vec::new();
    let mut put = |name: &str, draw: Box<dyn Fn(&mut Rig, &Cam)>| all.push((name.to_string(), draw));
    let by = &Shine::NONE;
    put("nest", Box::new(|r, c| bundle::nest(r, &lies(), c)));
    put("sign", Box::new(|r, c| bundle::sign(r, &Affine3A::IDENTITY, c)));
    put("lamp", Box::new(|r, c| bundle::lamp(r, &lies(), 0.0, c)));
    put("plate", Box::new(|r, c| bundle::plate(r, &lies(), c)));
    put("letter", Box::new(|r, c| bundle::letter(r, &lies(), 0.0, c)));
    put("open letter", Box::new(|r, c| bundle::letter(r, &lies(), 1.0, c)));
    put("bundle", Box::new(|r, c| bundle::bundle(r, &Affine3A::from_translation(Vec3::Y * 0.5), c)));
    put("postcard", Box::new(|r, c| bundle::card(Card::Postcard, r, &Affine3A::IDENTITY, c, by)));
    put("aunt's note", Box::new(|r, c| bundle::card(Card::Aunt, r, &Affine3A::IDENTITY, c, by)));
    put("answer", Box::new(|r, c| bundle::card(Card::Reply, r, &Affine3A::IDENTITY, c, by)));
    put("seal", Box::new(|r, c| bundle::seal(r, &Affine3A::IDENTITY, c, by)));
    put("boat", Box::new(|r, c| bundle::boat(r, &lies(), c, by)));
    put("plane", Box::new(|r, c| bundle::plane(r, &lies(), c, by)));
    put("ladybird", Box::new(|r, c| bundle::ladybird(r, &lies(), c, by)));
    put("tub", Box::new(|r, c| Tub::new(TUB).draw(r, &Affine3A::IDENTITY, false, c)));
    put("tub upside down", Box::new(|r, c| Tub::new(TUB).draw(r, &Affine3A::from_rotation_x(PI), false, c)));
    put("tub that tumbles", Box::new(|r, c| Tub::new(TUB).draw(r, &(Affine3A::from_rotation_x(0.9) * Affine3A::from_rotation_z(0.5)), true, c)));
    put("skirt", Box::new(|r, c| Tub::new(SKIRT).draw(r, &Affine3A::from_rotation_z(0.09), true, c)));
    put("board", Box::new(|r, c| Board::new(Vec2::new(1.16, 0.46), 0.0, Stuff::Paper).draw(r, &lies(), Side::Words("正在上班", 0.22), Side::Bare, c)));
    put("foam", Box::new(|r, c| foam::show("")(r, c, 2.0)));
    put("crate", Box::new(|r, c| CrateBox::default().draw(r, &lies(), [0.14; 2], Peep::default(), c)));
    for (k, name) in food::NAMES.into_iter().enumerate() {
        put(name, Box::new(move |r, c| food::Food::new(k).draw(r, &Affine3A::IDENTITY, 0.0, c)));
    }
    for (k, name) in souvenir::NAMES.into_iter().enumerate() {
        put(name, Box::new(move |r, c| souvenir::draw(k, r, &Affine3A::IDENTITY, c)));
    }
    all
}

#[test]
fn each_is_seen_on_a_white_desktop() {
    let mut bad = Vec::new();
    for (name, draw) in things() {
        let lost = Picture::of(&*draw, ROOM, USUAL).faint();
        println!("{name}: {:.0}% of its rim is lost on white", lost * 100.0);
        if lost > 0.05 {
            bad.push(format!("{name} {:.0}%", lost * 100.0));
        }
    }
    assert!(bad.is_empty(), "their rims melt into a white desktop: {bad:?}");
}

#[test]
fn nothing_is_brighter_than_its_beak() {
    let most = beak(LARGE);
    let mut bad = Vec::new();
    let mut ask = |name: &str, much: f32| {
        println!("{name}: {much:.3}, its beak {most:.3}");
        if much > most {
            bad.push(format!("{name} {much:.3}"));
        }
    };
    for (name, draw) in things() {
        ask(&name, Picture::of(&*draw, ROOM, LARGE).strong(|_, _| true));
    }
    let line = rope::swing([Vec3::new(-0.8, 0.6, 0.0), Vec3::new(0.8, 0.6, 0.0)], 0.0, rope::Swing { high: 2.4, deep: 1.0, ahead: 0.3 });
    ask("rope", Picture::of(&|r, c| rope::draw(&line, &rope::Look::default(), r, c), ROOM, LARGE).strong(|_, _| true));
    for who in 0..2 {
        ask("chick", Picture::of(&|r, c| Chick::new(who).draw(r, c), ROOM, LARGE).strong(|_, _| true));
    }
    // And what falls from the sky for it to catch.
    let treats = Treats::new();
    ask("pepper", Picture::of(&|r, c| treats.pepper(r, &Affine3A::IDENTITY, c), ROOM, LARGE).strong(|_, _| true));
    ask("gum", Picture::of(&|r, c| treats.gum(r, &Affine3A::IDENTITY, c), ROOM, LARGE).strong(|_, _| true));
    assert!(bad.is_empty(), "stronger than its beak ({most:.3}): {bad:?}");
}

#[test]
fn round_things_have_no_corners() {
    let mut bad = Vec::new();
    let mut ask = |name: &str, off: f32| {
        println!("{name}: its outline is {off:.3} pixels off");
        if off > 0.09 {
            bad.push(format!("{name} {off:.3}"));
        }
    };
    // The nest from below its middle, where no straw sticks out.
    let p = Picture::of(&|r, c| bundle::nest(r, &lies(), c), ROOM, LARGE);
    ask("nest", p.corners(p.cam.at(Vec3::Y * 0.10), PI + 0.35, TAU - 0.35));
    let p = Picture::of(&|r, c| bundle::plate(r, &Affine3A::from_rotation_x(1.2), c), ROOM, LARGE);
    ask("plate", p.corners(p.cam.at(Vec3::Y * 0.03), 0.0, TAU));
    // Their heads down to the scarf, from three sides.
    for (who, yaw) in [(0, 0.0), (1, 0.4), (0, -1.1)] {
        let p = Picture::of(&|r, c| Chick { yaw, head: Vec3::ZERO, ..Chick::new(who) }.draw(r, c), ROOM, LARGE);
        ask("chick", p.corners(p.cam.at(Vec3::Y * 0.56), 0.1, PI - 0.1));
    }
    assert!(bad.is_empty(), "their outlines have corners: {bad:?}");
}

/// While it looks out of the reeds it still stands below the ground, and whatever is not green between their feet is taken
/// away for being the duck (see acts/away/call.rs). So down there the line around them is green as well.
#[test]
fn the_reeds_have_green_feet() {
    for unit in [USUAL, LARGE] {
        let p = Picture::of(&|r, c| bundle::stand(r, Vec3::ZERO, 1.0, 0.0, 0.8, c), [2.0, 2.0, 2.4, 0.4], unit);
        let [from, to] = [-0.42, 0.33].map(|z| p.cam.at(Vec3::Z * z).y as i32);
        let feet: Vec<Px> = p.each().filter(|&(_, y)| y >= from && y <= to).map(|(x, y)| p.at(x, y)).filter(|c| c[3] > 0).collect();
        let lost = feet.iter().filter(|c| c[0] >= c[1]).count() as f32 / feet.len() as f32;
        println!("reeds: {:.1}% of their feet would be taken for the duck", lost * 100.0);
        assert!(lost < 0.003, "{:.1}% of their feet would be taken for the duck", lost * 100.0);
    }
}

#[test]
fn a_chick_is_no_penguin() {
    for who in 0..2 {
        // In front there is neither a pale belly nor the loose end of a scarf: from the feet up to the wool around the
        // neck all of it is yellow.
        let p = Picture::of(&|r, c| Chick::new(who).draw(r, c), ROOM, LARGE);
        for i in -6..=6 {
            for j in 0..=8 {
                let at = p.cam.at(Vec3::new(i as f32 * 0.018, 0.10 + j as f32 * 0.018, 0.2));
                let c = p.at(at.x as i32, at.y as i32);
                assert!(c[3] > 250 && chroma(c) > 0.10 && c[0] > c[1] && c[1] > c[2], "{who}: there is {c:?} on its belly, {i} {j}");
            }
        }
        // Nor does that end peep out under a wing when it turns a little: there it would be but a pale speck.
        for yaw in [-0.55, -0.4, -0.3, 0.3, 0.4, 0.55] {
            let p = Picture::of(&|r, c| Chick { yaw, ..Chick::new(who) }.draw(r, c), ROOM, LARGE);
            let (top, low) = (p.cam.at(Vec3::Y * 0.22).y as i32, p.cam.at(Vec3::Y * 0.05).y as i32);
            let pale = p.each().filter(|&(x, y)| y > top && y < low && p.at(x, y)[3] > 250 && p.at(x, y)[2] > 140).count();
            assert_eq!(pale, 0, "{who}, turned by {yaw}: so many pixels of its scarf are seen under a wing");
        }
    }
}
