//! Photographs of days gone by, and its card.
use super::{code, nature, traits, Stage, GROWN, LANKY, NATURES, SHOWN};
use crate::acts::keys::wings;
use crate::acts::together::{school, DEEDS};
use crate::canvas::{circle, ink, round_box, Canvas, Coat};
use crate::face::Eye;
use crate::mien::{self, Mien};
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::{bar::Bar, egg, toys};
use crate::rig::{Cam, Hook, Rig};
use crate::text;
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};

/// One picture of its album: the same as `Moment`, for a photograph is made anew whenever somebody looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub kind: u16,
    pub day: u32,
    pub wear: u8,
    pub stage: u8,
}
impl From<super::Moment> for Shot {
    fn from(m: super::Moment) -> Shot {
        Shot { kind: m.kind, day: m.day, wear: m.wear, stage: m.stage }
    }
}

/// The picture on a photograph without its white rim, in 1/96 inch, and its pixels for one of those: sharp on every screen.
pub(crate) const PRINT: Vec2 = vec2(86.0, 99.0);
const FINE: f32 = 2.0;

/// What it does in the picture of this kind, and what stands beside that.
struct Scene {
    face: Mien,
    pose: fn(&mut Pose),
    words: &'static str,
}
fn scene(kind: u16) -> Scene {
    let s = |face, pose, words| Scene { face, pose, words };
    let akimbo: fn(&mut Pose) = |p| {
        wings(p, 0.80, -0.35);
        p.squash = 1.03;
    };
    match kind {
        1 => s(mien::CURIOUS.looking(0.3, 0.6), |p| {
            p.hips.y = -0.08;
            wings(p, 0.45, 0.2);
            p.foot.iter_mut().zip([1.0, -1.0]).for_each(|(f, m)| (f.at, f.pitch) = (vec3(0.08 * m, 0.03, 0.38), 1.0));
        }, "出壳。世界有点大，我先占一点。"),
        2 => s(mien::SURPRISED.looking(0.0, -1.0), |p| {
            p.head.x = -0.40;
            wings(p, 0.55, 0.0);
            p.foot[0].pitch = 0.7;
        }, "脚先长大了，没跟我商量。"),
        3 => s(mien::SMUG, akimbo, "地板低了。查过了，不是我。"),
        4..=6 => s(mien::HAPPY.looking(0.2, 1.0), |p| {
            wings(p, 1.35, 0.0);
            (p.at.y, p.head.x) = (0.10, 0.16);
        }, ["小班毕业。帽子先飞走的。", "中班毕业。老师哭了，我没笑。", "大班毕业。现在归我教书。"][kind as usize - 4]),
        7 => s(mien::LAUGH, |p| {
            wings(p, 1.25, 0.0);
            (p.at.y, p.squash) = (0.26, 1.08);
            p.foot.iter_mut().for_each(|f| f.pitch = -0.6);
        }, "破了纪录。绳子可以作证。"),
        8 => s(mien::TOUCHED, |p| {
            p.wing[0].raise = 1.2;
            p.head.z = 0.14;
        }, "回来了。不是想你，是顺路。"),
        9 => s(mien::WINK, |p| {
            p.wing[1].raise = 1.2;
            p.head.z = -0.14;
        }, "七天。勉强算认识了。"),
        10 => s(mien::SMUG, akimbo, "三十天。你毕业了，我说的。"),
        11 => s(mien::LAUGH, |p| {
            wings(p, 1.45, 0.0);
            p.at.y = 0.14;
        }, "一百天！举翅膀是伸懒腰。"),
        12 => s(mien::LOVE, |p| {
            wings(p, 1.35, 0.2);
            p.roll = 0.10;
        }, "一年。眼睛里那是反光。"),
        13 => s(mien::BLISS, |p| wings(p, 0.35, 1.1), "第一件家当。它归我，我归它。"),
        14 => s(mien::TICKLED, |p| {
            (p.beak, p.squash) = (0.9, 0.88);
            p.head.x = -0.30;
            p.lean.x = -0.12;
            wings(p, 0.75, -0.5);
            p.tuft.y = 0.7;
        }, "阿嚏。鼻子自己拍的。"),
        _ => match DEEDS.get((kind as usize).wrapping_sub(100)).map_or("", |d| d.name) {
            "gym" => s(mien::HUFFY.looking(0.0, 0.6), |p| wings(p, 0.95, 0.9), "头一回举重。照片很重。"),
            "read" => s(mien::KEEN.looking(0.0, -0.9), |p| {
                p.head.x = -0.24;
                wings(p, 0.20, 1.0);
            }, "头一回看书。书拿对了。"),
            "hide" => s(mien::SHY, |p| {
                p.yaw = 0.75;
                p.head.y = -0.5;
            }, "头一回躲好。你怎么拍到的？"),
            "work" => s(mien::MONDAY, |p| {
                p.head.z = 0.20;
                p.squash = 0.95;
            }, "头一天上班。也想下班。"),
            "bath" => s(mien::BLISS, |p| wings(p, 1.0, 0.3), "头一回洗澡。水很荣幸。"),
            "belly" => s(mien::TICKLED, |p| {
                wings(p, 1.0, -0.2);
                p.lean.x = 0.10;
            }, "头一回当画纸。痒。"),
            "tug" => s(mien::HUFFY, |p| {
                p.lean.z = 0.20;
                p.wing[0].raise = 1.1;
                p.foot[0].pitch = 0.6;
            }, "头一回拔河。绳子出画了。"),
            "bike" => s(mien::STARTLED, |p| {
                p.roll = -0.14;
                wings(p, 1.2, 0.0);
            }, "头一回骑车。没人扶，真的？"),
            "cake" => s(mien::CHEWING, |p| wings(p, 0.45, 0.8), "头一回打年糕。嘴里没有。"),
            "sing" => s(mien::BLISS, |p| {
                (p.beak, p.head.x) = (1.0, 0.24);
                p.wing[0].raise = 1.3;
                p.wing[1].raise = 0.6;
            }, "头一回开嗓。照片听不见。"),
            "pump" => s(mien::SURPRISED, |p| {
                (p.swell.ball, p.at.y) = (0.5, 0.12);
                wings(p, 1.1, 0.0);
            }, "头一回打气。是镜头胀了。"),
            "bowls" => s(mien::SQUINT, |p| p.head.x = -0.12, "头一回猜碗。我全看见了。"),
            "photo" => s(mien::SPEECHLESS, |p| p.squash = 1.05, "头一回照相。没人教我笑。"),
            "school" => s(mien::KEEN, |p| p.wing[0].raise = 1.5, "头一天上学。先举为敬。"),
            _ => s(mien::SMUG, akimbo, "忘了哪天，反正很好看。"),
        },
    }
}
/// What stands beside the photograph.
pub fn words(kind: u16) -> &'static str {
    scene(kind).words
}
/// How it stands there: in the picture, and again when somebody asks for that.
pub(crate) fn posed(kind: u16) -> Pose {
    let (s, mut p) = (scene(kind), Pose { life: 0.0, curious: 0.0, ..Pose::default() });
    s.face.put(&mut p);
    (s.pose)(&mut p);
    p
}
/// What it had with it.
fn things(kind: u16, rig: &mut Rig, cam: &Cam) {
    let deed = DEEDS.get((kind as usize).wrapping_sub(100)).map_or("", |d| d.name);
    if kind == 1 {
        let on = rig.hook(Hook::Crown) * Affine3A::from_scale_rotation_translation(Vec3::splat(0.62), Quat::from_rotation_z(-0.16), vec3(0.03, -0.10, 0.0));
        egg::cap(rig, &on, cam);
    } else if deed == "gym" {
        let [a, b] = [Hook::WingL, Hook::WingR].map(|h| Vec3::from(rig.hook(h).translation));
        Bar { size: 0.98, ..Bar::new((a + b) * 0.5 * vec3(1.0, 1.0, 0.0) + vec3(0.0, 0.02, 1.0), 0.06, 0.0, 0.0) }.draw(rig, cam);
    } else if deed == "read" {
        let at = Affine3A::from_scale_rotation_translation(Vec3::splat(0.95), Quat::from_rotation_x(-0.25), vec3(0.0, 0.42, 1.05));
        toys::book(rig, &at, [0.40, 0.0], Vec2::ZERO, [0.0; 2], 0, cam);
    }
}

/// Takes the picture that somebody waits for (`Desk::wants`), and lays it into `Desk::print`.
pub(crate) fn develops(p: &mut Pet) {
    let Some(shot) = p.desk.wants.take() else { return };
    let fine = FINE * p.area().scale.max(p.letters);
    let (w, h) = ((PRINT.x * fine) as usize, (PRINT.y * fine) as usize);
    let unit = 41.0 * fine;
    let mut c = p.still(&posed(shot.kind), shot.stage, shot.wear, [w, h], vec2(0.5 * w as f32, h as f32 - 10.0 * fine), unit, &|rig, cam| things(shot.kind, rig, cam));
    if (4..=6).contains(&shot.kind) {
        hat(&mut c, vec2(0.76 * w as f32, 0.13 * h as f32), fine);
    }
    // Warm paper behind it, and it stands on something.
    let mut ground = Canvas::new(w, h);
    for y in 0..h {
        let v = y as f32 / h as f32;
        let floor = v > 0.84;
        let t = crate::canvas::tone(if floor { 0xF3D3A0 } else { 0xFDEFD2 }) - crate::canvas::tone(0x080A10) * glam::vec4(1.0, 1.0, 1.0, 0.0) * v;
        (0..w).for_each(|x| ground.put(x, y, t));
    }
    let feet = vec2(0.5 * w as f32, h as f32 - 9.0 * fine);
    ground.wash(feet, 34.0 * fine, |q| (0x8A5A30, 0.30 * (1.0 - (q / vec2(30.0, 5.0) / fine).length()).clamp(0.0, 1.0)));
    ground.over(&c);
    p.desk.print = Some((shot, ground));
}
/// A square cap with a tassel, on its way up.
fn hat(c: &mut Canvas, mid: Vec2, s: f32) {
    c.shape(mid + vec2(0.0, 4.0) * s, 14.0 * s, ink(0x34466B, 1.0), |p| round_box(p, vec2(6.5, 4.0) * s, 2.0 * s));
    c.shape(mid, 18.0 * s, ink(0x465C8C, 1.0), |p| ((p.x.abs() + 2.1 * p.y.abs()) - 14.0 * s) * 0.43);
    c.shape(mid, 18.0 * s, ink(0xE8A33C, 1.0), |p| crate::canvas::capsule(p, Vec2::ZERO, vec2(-11.0, 7.0) * s, 0.8 * s));
    c.shape(mid + vec2(-11.0, 8.0) * s, 4.0 * s, ink(0xE8A33C, 1.0), |p| circle(p, 2.0 * s));
}

// ---- the card ----

const CARD: Vec2 = vec2(360.0, 220.0);
/// Its head is higher than the card.
const OVER: f32 = 26.0;
const PAD: f32 = 10.0;
const BROWN: u32 = 0x6B4527;

/// How many of five peas somebody has who has come so far.
fn peas(n: u32) -> usize {
    [1, 4, 9, 16, 30].iter().filter(|&&k| n >= k).count()
}
/// Its card as a picture. `s`: pixels for 1/96 inch.
pub(crate) fn paint(p: &mut Pet, s: f32) -> Canvas {
    let mut c = Canvas::new(((CARD.x + 2.0 * PAD) * s) as usize, ((CARD.y + OVER + 2.0 * PAD) * s) as usize);
    let from = vec2(PAD, PAD + OVER);
    let at = |x: f32, y: f32| (from + vec2(x, y)) * s;
    let coat = Coat { top: 0xFFFBF0, low: 0xFBEBCB, rim: ink(0xC79A63, 1.0), wide: 1.4 * s, soft: 7.0 * s, shade: 0.26 };
    c.thing(at(0.5 * CARD.x, 0.5 * CARD.y), CARD * 0.5 * s, &coat, 1.0, |q| (round_box(q, CARD * 0.5 * s, 18.0 * s), 0.0));
    // Its picture, and it does not keep to that.
    let half = vec2(66.0, 72.0) * s;
    let frame = Coat { top: 0xFFE3B8, low: 0xFFCB8E, rim: ink(0xE2B075, 1.0), wide: 1.2 * s, soft: 0.5, shade: 0.0 };
    c.thing(at(86.0, 92.0), half, &frame, 1.0, |q| (round_box(q, half, 14.0 * s), 0.0));
    c.wash(at(86.0, 152.0), 60.0 * s, |q| (0x8A5A30, 0.30 * (1.0 - (q / vec2(52.0, 8.0) / s).length()).clamp(0.0, 1.0)));
    let mut pose = Pose { life: 0.0, ..Pose::default() };
    mien::SMUG.looking(0.5, 0.1).put(&mut pose);
    pose.wing[0].raise = 1.15;
    pose.head.z = -0.10;
    pose.face.eye[1] = Eye::OPEN;
    let (stage, wear) = (p.memory.grow.stage() as u8, p.memory.wear);
    let size = [(180.0 * s) as usize, (200.0 * s) as usize];
    let duck = p.still(&pose, stage, wear, size, vec2(90.0, 186.0) * s, 80.0 * s, &|_, _| {});
    let to = (at(86.0, 153.0) - vec2(90.0, 186.0) * s).round();
    c.lay(&duck, to.x as i32, to.y as i32, 1.0);

    let m = &p.memory;
    let write = |c: &mut Canvas, x: f32, y: f32, size: f32, rgb: u32, words: &str| text::write(c, at(x, y), (size * s).round(), ink(rgb, 1.0), words);
    text::write_heavy(&mut c, at(180.0, 34.0), (30.0 * s).round(), ink(0xD9772B, 1.0), "GAGA");
    write(&mut c, 180.0, 62.0, 15.0, BROWN, &format!("{}，第 {} 天", NATURES[nature(m)], m.days(p.now.unix)));
    for (i, (name, n)) in ["学问", "力气", "派头"].into_iter().zip(traits(m)).enumerate() {
        let y = 88.0 + 21.0 * i as f32;
        write(&mut c, 180.0, y, 14.0, BROWN, name);
        for k in 0..5 {
            let on = k < peas(n);
            let coat = Coat { top: if on { 0xB6DC83 } else { 0xF6E6C6 }, low: if on { 0x7FB04E } else { 0xEFD9B0 }, rim: ink(if on { 0x5E8A38 } else { 0xD9BC8B }, 1.0), wide: 0.9 * s, soft: 0.5, shade: 0.0 };
            c.thing(at(228.0 + 21.0 * k as f32, y), Vec2::splat(7.0 * s), &coat, 1.0, |q| (circle(q, 7.0 * s), if on { (1.0 - circle(q - vec2(-2.0, -2.4) * s, 1.2 * s).max(0.0) / s).clamp(0.0, 0.7) } else { 0.0 }));
        }
    }
    if school::READY {
        write(&mut c, 180.0, 151.0, 14.0, BROWN, ["还没上学，太聪明了", "小班在读", "中班在读", "大班在读", "三个班都毕业了"][if m.grow.class == 0 { 0 } else { (1 + m.grow.class as usize / 4).min(4) }]);
    }
    // Its number, along the foot.
    c.wash(at(180.0, 178.0), 170.0 * s, |q| (0xD9BC8B, if q.x.abs() < 160.0 * s && q.y.abs() < 0.6 * s { 0.8 } else { 0.0 }));
    let (number, size) = (code(m.grow.id), (19.0 * s).round());
    let wide = text::measure(&number, size).x;
    write(&mut c, 22.0, 199.0, 16.0, 0xA97E50, "编号");
    text::write_heavy(&mut c, at(CARD.x - 22.0, 199.0) - vec2(wide, 0.0), size, ink(BROWN, 1.0), &number);
    c
}

/// Its card as words, for whoever wants to visit it one day: "gaga-card 1", a line for each thing, "end".
pub fn text(p: &Pet) -> String {
    let (m, g) = (&p.memory, &p.memory.grow);
    let [a, b, c] = traits(m);
    let set: String = g.set.iter().map(|k| format!("set {k}\n")).collect();
    format!("gaga-card 1\nid {}\nstage {}\ndays {}\nnature {}\ntraits {a} {b} {c}\nclass {}\nwear {}\n{set}made {}\nend\n", g.id, g.stage() as u8, m.days(p.now.unix), nature(m), g.class, m.wear, g.made)
}
/// What stands on the card of somebody else.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub id: u64,
    pub stage: u8,
    pub days: u32,
    pub nature: u8,
    pub traits: [u32; 3],
    pub class: u8,
    pub wear: u8,
    pub set: Vec<u8>,
    pub made: u32,
}
/// None: that is no card. What cannot be is as good as missing.
pub fn read(text: &str) -> Option<Card> {
    let mut lines = text.lines().map(str::trim_end);
    if text.len() > 1000 || lines.next() != Some("gaga-card 1") {
        return None;
    }
    let mut c = Card::default();
    for l in lines {
        if l == "end" {
            return Some(c);
        }
        let (name, rest) = l.split_once(' ').unwrap_or((l, ""));
        let n: Vec<u64> = rest.split(' ').map_while(|v| v.parse().ok()).collect();
        let one = |most: u64| n.first().copied().filter(|v| *v <= most);
        match name {
            "id" => c.id = one((1 << 50) - 1).unwrap_or(0),
            "stage" => c.stage = one(2).unwrap_or(0) as u8,
            "days" => c.days = one(99_999).unwrap_or(0) as u32,
            "nature" => c.nature = one(NATURES.len() as u64 - 1).unwrap_or(0) as u8,
            "traits" if n.len() == 3 && n.iter().all(|v| *v <= 99) => c.traits = [n[0] as u32, n[1] as u32, n[2] as u32],
            "class" => c.class = one(12).unwrap_or(0) as u8,
            "wear" => c.wear = one(crate::dress::THINGS.len() as u64).unwrap_or(0) as u8,
            "set" if c.set.len() < SHOWN => c.set.extend(one(63).map(|v| v as u8)),
            "made" => c.made = one(9_999_999).unwrap_or(0) as u32,
            _ => {}
        }
    }
    None
}

/// It is as old as that, for a picture: what `Grow` says then.
pub(crate) fn aged(stage: u8) -> (bool, u8, u32) {
    match stage {
        k if k >= Stage::Grown as u8 => (false, 2, GROWN),
        0 => (true, 0, 0),
        k => (true, k, LANKY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    #[test]
    fn a_card_reads_as_it_was_written() {
        let now = Now { unix: 1_781_524_800.0, hour: 12, month: 6, day: 15, ..Now::default() };
        let mut p = Pet::new(3, now);
        p.memory.born = now.unix - 86_400.0 * 129.5;
        p.begin();
        (p.memory.wear, p.memory.grow.class, p.memory.grow.made, p.memory.grow.set) = (2, 5, 44, vec![1, 33]);
        let c = read(&text(&p)).expect("no card");
        assert_eq!((c.id, c.stage, c.days, c.class, c.wear, c.made), (p.memory.grow.id, 2, 130, 5, 2, 44));
        assert_eq!((c.set, c.traits), (vec![1, 33], traits(&p.memory)));
        assert_eq!(read("gaga-card 1\nid 5\n"), None);
        assert_eq!(read("gaga-card 2\nend"), None);
        assert_eq!(read("gaga-card 1\nclass 99\nhat 3\nwear 200\nend"), Some(Card::default()));
        assert_eq!(read(&format!("gaga-card 1\n{}end", "set 1\n".repeat(200))), None);
    }
}
