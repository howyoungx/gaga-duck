//! studio flat: everything flat on one picture, on five kinds of ground, at 100%, 150% and 200%.
use crate::Sheet;
use gaga_core::bubble::Bubble;
use gaga_core::canvas::{ink, Canvas};
use gaga_core::fx::{Bit, Fx};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::hud::Hud;
use gaga_core::paper::{Paper, Sign};
use gaga_core::pose::Pose;
use gaga_core::raster::Raster;
use gaga_core::rig::{Cam, Rig, TILT};
use gaga_core::soft::Soft;
use gaga_core::text;
use gaga_core::util::Rng;
use std::time::Instant;

/// What people have on their screens: a white window, a grey one, the dark, the blue that comes with the computer, flowers.
const GROUNDS: usize = 5;

pub fn ground(kind: usize, x: f32, y: f32) -> [u8; 3] {
    let mix = |a: Vec3, b: Vec3, k: f32| a.lerp(b, k.clamp(0.0, 1.0));
    let c = match kind {
        0 => Vec3::splat(255.0),
        1 => Vec3::new(233.0, 235.0, 239.0),
        2 => Vec3::new(30.0, 33.0, 41.0),
        3 => mix(Vec3::new(20.0, 92.0, 178.0), Vec3::new(70.0, 164.0, 232.0), 0.5 + 0.5 * (x * 0.0021 + (y * 0.004).sin()).sin()),
        _ => {
            let mut c = mix(Vec3::new(58.0, 124.0, 116.0), Vec3::new(150.0, 190.0, 130.0), 0.5 + 0.5 * (x * 0.013).sin() * (y * 0.017).cos());
            for k in 0..9 {
                let (i, j) = ((x / 62.0).floor() + (k % 3) as f32 - 1.0, (y / 62.0).floor() + (k / 3) as f32 - 1.0);
                let h = |s: f32| (((i * 12.99 + j * 78.23 + s) * 1.37).sin() * 43758.55).fract().abs();
                let d = Vec2::new(x - (i + 0.2 + 0.6 * h(1.0)) * 62.0, y - (j + 0.2 + 0.6 * h(2.0)) * 62.0);
                let r = (14.0 + 16.0 * h(3.0)) * (0.78 + 0.22 * (d.y.atan2(d.x) * 5.0 + h(4.0) * 6.0).cos());
                let petal = [Vec3::new(250.0, 236.0, 240.0), Vec3::new(226.0, 92.0, 122.0), Vec3::new(247.0, 190.0, 70.0), Vec3::new(120.0, 82.0, 160.0)][(h(5.0) * 4.0) as usize % 4];
                c = mix(c, petal, r - d.length());
                c = mix(c, Vec3::new(250.0, 210.0, 90.0), r * 0.32 - d.length());
            }
            c
        }
    };
    [c.x as u8, c.y as u8, c.z as u8]
}

/// An empty picture of so many 1/96 inch at scale `s`.
fn blank(w: f32, h: f32, s: f32) -> Canvas {
    Canvas::new((w * s) as usize, (h * s) as usize)
}

const LINES: [&str; 10] = [
    "我不胖，浮力大而已。嘎！",
    "放我下来，我自己会掉。",
    "脸借你，记得还。鸭子睡觉啦",
    "到岗。岗位是圆。酱爆鱿鱼",
    "是绳子先动的手！……晚安～",
    "“你好”《信》（真的）「嘎」—·、；：？",
    "♪♫♥♡★☆ →←↑↓ ×＋＝±°℃",
    "12:30 $5 50% a@b #1 & * _ ~ ^ [x] {y}",
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "abcdefghijklmnopqrstuvwxyz 0123456789",
];

/// Letters as they are read, on the paper of the bubble.
fn words(s: f32) -> Canvas {
    let mut c = blank(620.0, 480.0, s);
    c.px.fill([255, 251, 242, 255]);
    let mut y = 14.0;
    for size in [13.0f32, 14.0, 15.0, 16.0] {
        for (i, l) in LINES.iter().enumerate() {
            text::write(&mut c, Vec2::new(if i % 2 == 0 { 10.0 } else { 310.0 }, y) * s, (size * s).round(), ink(0x5A3E2B, 1.0), l);
            y += if i % 2 == 1 { size * 1.5 } else { 0.0 };
        }
        y += 8.0;
    }
    c
}

fn numbers(s: f32) -> Canvas {
    let mut c = blank(480.0, 210.0, s);
    let (brown, white) = (ink(0x5B3A1E, 1.0), ink(0xFFFFFF, 1.0));
    let mut put = |x: f32, y: f32, size: f32, fill, rim, words: &str| text::write_rimmed(&mut c, Vec2::new(x, y) * s, size * s, fill, rim, words);
    put(240.0, 40.0, 68.0, brown, white, "0123456789");
    put(80.0, 105.0, 50.0, ink(0xFFC83D, 1.0), ink(0x7A4312, 1.0), "128");
    put(280.0, 105.0, 50.0, brown, white, "23 个！");
    put(100.0, 158.0, 30.0, brown, white, "新纪录！");
    put(230.0, 158.0, 34.0, ink(0xFF7F9E, 1.0), white, "嘎？！");
    put(370.0, 158.0, 20.0, brown, white, "最好 41 还差 3");
    put(120.0, 192.0, 15.0, brown, white, "最好 41 还差 3 嘎嘎！");
    c
}

const BITS: [Bit; 11] = [
    Bit::Heart, Bit::Star, Bit::Drop, Bit::Sweat, Bit::Puff, Bit::Note, Bit::Zed, Bit::Feather, Bit::Crumb(0xF2C230),
    Bit::Confetti(0xFF7F9E), Bit::Confetti(0x5CC4F0),
];

/// Every kind in its own column, so many moments of it from top to bottom.
fn bits(s: f32, rows: usize) -> Canvas {
    let (w, h) = (62.0, 92.0);
    // With some sky above the first row, or its hearts would give way to the upper edge of the screen.
    let mut c = blank(w * BITS.len() as f32, h * (rows + 1) as f32, s);
    // A bubble, even a silent one, ends a picture: the letters and signs of the one before are not in the way here.
    Bubble::default().draw(&mut c, &Cam::new(0.0, 0.0, 100.0 * s, TILT), 0.0, s);
    let mut rng = Rng::new(8);
    let mut all = BITS.map(|b| {
        let mut f = Fx::default();
        f.pop(b, Vec2::new(0.0, if matches!(b, Bit::Puff | Bit::Crumb(_)) { 0.1 } else { 0.35 }), &mut rng);
        f
    });
    for r in 0..rows {
        for (i, f) in all.iter_mut().enumerate() {
            for _ in 0..if r == 0 { 9 } else if BITS[i] == Bit::Feather { 40 } else { 13 } {
                f.step(1.0 / 60.0);
            }
            f.draw(&mut c, &Cam::new(w * (i as f32 + 0.5) * s, h * (r as f32 + 1.85) * s, 100.0 * s, TILT));
        }
    }
    let mut o = blank(w * BITS.len() as f32, h * rows as f32, s);
    o.lay(&c, 0, -(h * s) as i32, 1.0);
    o
}

const SAID: [(&str, &str); 9] = [
    ("嘎！", ""),
    ("手松点，脸要漏了。", ""),
    ("放我下来，我自己会掉。", ""),
    ("晚安，梦里给你留根草。", "晚安"),
    ("去摇绳子吗？", "走！"),
    ("嘎？", "再坐会儿"),
    ("今天的风是橘子味的，你闻到了没有呀", ""),
    ("我刚跳了 38 个，你要不要也来一个？", "陪它跳绳"),
    ("别走，就再坐一会儿嘛，一小会儿。", "好"),
];

/// It says one of SAID, `t` seconds ago.
fn say(i: usize, t: f32) -> Bubble {
    let mut b = Bubble::default();
    let (w, r) = SAID[i];
    if r.is_empty() { b.say(w) } else { b.say_and_hear(w, r, None) }
    b.step(t);
    b
}

/// Every bubble at rest; below, one that comes and goes, and at last one that is just being answered.
fn bubbles(s: f32) -> Canvas {
    let mut c = blank(840.0, 420.0, s);
    let (cell, small) = (Vec2::new(280.0, 92.0) * s, Vec2::new(140.0, 72.0) * s);
    let show = |c: &mut Canvas, b: &mut Bubble, at: Vec2, cell: Vec2| {
        let mut one = Canvas::new(cell.x as usize, cell.y as usize);
        b.draw(&mut one, &Cam::new(cell.x * 0.5, cell.y - 6.0 * s, 100.0 * s, TILT), 0.0, s);
        c.lay(&one, at.x as i32, at.y as i32, 1.0);
    };
    for i in 0..SAID.len() {
        show(&mut c, &mut say(i, 1.0), Vec2::new((i % 3) as f32, (i / 3) as f32) * cell, cell);
    }
    let gone = 1.6 + 6.0 * 0.16 + 3.0;
    for (k, t) in [0.02, 0.05, 0.08, 0.13, 0.19, 0.26, 0.34, 0.45, gone - 0.14, gone - 0.10, gone - 0.06].into_iter().enumerate() {
        show(&mut c, &mut say(4, t), Vec2::new((k % 6) as f32, (k / 6) as f32) * small + Vec2::Y * 3.0 * cell.y, small);
    }
    let mut b = say(4, 1.0);
    show(&mut Canvas::new(1, 1), &mut b, Vec2::ZERO, small);
    b.answered(small * 0.5);
    show(&mut c, &mut b, Vec2::new(5.0 * small.x, 3.0 * cell.y + small.y), small);
    c
}

/// How far the screen reaches to the left of the feet, up, and to the right, if nobody asks.
const FAR: [f32; 3] = [9999.0; 3];

/// The duck, `t` seconds after it said something and `fx` began, as `Pet::frame` draws it; and where its feet are in the
/// picture. `size`: pixels per duck unit at 100%.
fn duck(s: f32, size: f32, pose: &Pose, said: usize, t: f32, seen: [f32; 3], fx: impl Fn(&mut Fx, &mut Rng)) -> (Canvas, Vec2) {
    let u = size * s;
    let mut b = say(said, t);
    let feet = Vec2::new(1.75, (2.05 + pose.at.y + b.height() / size).max(2.75)) * u;
    let mut body = Canvas::new((3.5 * u) as usize, (feet.y + 0.45 * u) as usize);
    let mut air = Canvas::new(body.w, body.h);
    let cam = Cam::new(feet.x, feet.y, u, TILT);
    let mut rig = Rig::new();
    rig.bend(pose, &Soft::default(), &cam);
    rig.draw(&mut Raster::new(body.w, body.h), &mut body.px, pose, true, u);
    let mut f = Fx::default();
    fx(&mut f, &mut Rng::new(11));
    (0..(t * 60.0) as usize).for_each(|_| f.step(1.0 / 60.0));
    b.within(feet.x - seen[0] * s, feet.y - seen[1] * s, feet.x + seen[2] * s);
    // Hearts look where the bubble was a moment ago.
    b.draw(&mut air, &cam, 2.05 + pose.at.y, s);
    air.clear(body.w, body.h);
    f.shadow(&mut air, &body, pose, &cam);
    f.draw(&mut air, &cam);
    b.draw(&mut air, &cam, 2.05 + pose.at.y, s);
    body.over(&air);
    (body, feet)
}

/// Small, medium (standing and in the air) and large: the words are as big as each other.
fn ducks(s: f32) -> Canvas {
    let mut c = blank(1150.0, 430.0, s);
    let up = |y: f32| Pose { at: Vec2::new(0.0, y), ..Pose::default() };
    let all = [
        duck(s, 74.0, &up(0.0), 7, 1.0, FAR, |_, _| {}),
        duck(s, 100.0, &up(0.0), 4, 0.8, FAR, |f, r| f.hearts(5, Vec2::new(0.0, 1.95), r)),
        duck(s, 100.0, &up(0.35), 1, 0.9, FAR, |f, r| (0..3).for_each(|i| f.pop(Bit::Feather, Vec2::new(0.6 * i as f32 - 0.6, 1.2), r))),
        duck(s, 134.0, &up(0.0), 6, 1.2, FAR, |f, r| f.hearts(3, Vec2::new(0.0, 1.95), r)),
    ];
    let mut x = 0;
    for (d, _) in &all {
        c.lay(d, x, (c.h - d.h) as i32, 1.0);
        x += d.w as i32 - (80.0 * s) as i32;
    }
    c
}

/// A small screen with the duck all along its edges, as near as it can get. What lies beyond is dimmed: nobody sees it.
fn edges(s: f32) -> Canvas {
    let (wide, high, rim) = (1500.0, 645.0, 70.0);
    let mut c = blank(wide + 2.0 * rim, high + rim, s);
    // Where its feet are on the screen, its size, and what it says.
    let all = [
        (80.0, 210.0, 100.0, 2), (400.0, 210.0, 100.0, 7), (740.0, 210.0, 100.0, 0), (1090.0, 156.0, 74.0, 4), (1420.0, 210.0, 100.0, 4),
        (60.0, 440.0, 74.0, 7), (420.0, 630.0, 134.0, 6), (770.0, 600.0, 74.0, 3), (1100.0, 600.0, 100.0, 7), (1420.0, 625.0, 100.0, 3),
    ];
    for (x, y, size, said) in all {
        let (d, feet) = duck(s, size, &Pose::default(), said, 1.0, [x, y, wide - x], |f, r| f.hearts(4, Vec2::new(0.0, 1.95), r));
        let at = Vec2::new(x + rim, y + rim) * s - feet;
        c.lay(&d, at.x.round() as i32, at.y.round() as i32, 1.0);
    }
    let (left, right, top) = ((rim * s) as usize, ((rim + wide) * s) as usize, (rim * s) as usize);
    for y in 0..c.h {
        for x in 0..c.w {
            if x < left || x >= right || y < top {
                c.blend(x, y, 0x000000, 0.6);
            }
        }
    }
    c
}

/// The stage of a game, `t` seconds after something happened: a jump, a record, the end, the end of a round that was
/// the best.
#[derive(Clone, Copy, PartialEq)]
enum Game {
    Jump,
    Record,
    End,
    Best,
}

/// `checks`: on the picnic cloth.
fn game(s: f32, what: Game, t: f32, checks: bool) -> Canvas {
    let u = 100.0 * s;
    let (mid, half) = (Vec2::new(0.0, 1.43), Vec2::new(2.76, 1.90));
    // The board hangs out of the cloth a little.
    let over = 0.12;
    let cam = Cam::new(half.x * u, (half.y + mid.y + over) * u, u, 0.21);
    let mut g = Hud::new(mid, half, 41);
    (g.shown, g.checks, g.keys) = (1.0, checks, Some(what == Game::Record));
    let ends = matches!(what, Game::End | Game::Best);
    match what {
        Game::Jump => {
            g.count(38);
            g.note = "还差 3".into();
        }
        Game::Record => {
            g.count(42);
            (g.note, g.gold) = ("新纪录！".into(), true);
        }
        Game::End => (g.count, g.board) = (23, Some(("23 个！".into(), "有点东西吧。".into()))),
        Game::Best => {
            (g.count, g.best, g.gold) = (128, 128, true);
            g.board = Some(("128 个！".into(), "这个数，我要讲给枕头听。".into()));
        }
    }
    let (mut body, mut air) = (blank(2.0 * half.x * 100.0, (2.0 * half.y + over) * 100.0, s), Canvas::default());
    let pose = Pose { at: Vec2::new(0.0, if ends { 0.0 } else { 0.3 }), ..Pose::default() };
    // At the end it has something to say, and is happy: board, bubble and hearts all at once.
    let (mut b, mut f) = (say(2, 0.0), Fx::default());
    if ends {
        f.hearts(5, Vec2::new(0.0, 1.95), &mut Rng::new(4));
    }
    for _ in 0..(t * 60.0) as usize {
        g.step(1.0 / 60.0);
        b.step(1.0 / 60.0);
        f.step(if t > 1.0 { 0.9 / (t * 60.0) } else { 1.0 / 60.0 });
    }
    let mut rig = Rig::new();
    rig.bend(&pose, &Soft::default(), &cam);
    let mut raster = Raster::new(body.w, body.h);
    for k in 0..2 {
        body.clear(body.w, body.h);
        air.clear(body.w, body.h);
        g.behind(&mut body, &cam);
        rig.draw(&mut raster, &mut body.px, &pose, true, u);
        g.front(&mut body, &cam);
        if ends && t > 1.0 {
            // This the games write themselves.
            let at = cam.at(Vec3::new(0.0, mid.y - half.y + 0.17, 0.0));
            text::write_rimmed(&mut body, at, (0.19 * u).max(13.0), ink(0x8A6236, 1.0), ink(0xFFFFFF, 1.0), "点一下再来");
        }
        // Hearts look where the bubble was a moment ago.
        if k > 0 {
            f.shadow(&mut air, &body, &pose, &cam);
            f.draw(&mut air, &cam);
        }
        if ends && t > 1.0 {
            b.draw(&mut air, &cam, 2.05, s);
        }
    }
    body.over(&air);
    body
}

/// A jump, a record, the end; the count that jumps, the board that comes down, the end of the best round.
fn games(s: f32) -> Canvas {
    let mut c = blank(566.0 * 3.0, 406.0 * 2.0 + 14.0, s);
    let all = [(Game::Jump, 0.8, false), (Game::Record, 0.8, false), (Game::End, 2.5, false), (Game::Jump, 0.05, true), (Game::End, 0.12, false), (Game::Best, 2.5, true)];
    for (i, (what, t, checks)) in all.into_iter().enumerate() {
        c.lay(&game(s, what, t, checks), ((i % 3) as f32 * 566.0 * s) as i32 + 7, ((i / 3) as f32 * 406.0 * s) as i32 + 7, 1.0);
    }
    c
}

/// The key that says "the space bar will do, too": it comes, shows that it can be pressed, is pressed and works, goes.
/// Without the stage, on bare ground: there it has to be seen, too.
fn keys(s: f32) -> Canvas {
    let cell = Vec2::new(118.0, 82.0) * s;
    let mut c = Canvas::new(8 * cell.x as usize, cell.y as usize);
    let mut g = Hud::new(Vec2::ZERO, Vec2::splat(1.0), 0);
    (g.shown, g.tally, g.keys) = (1.0, 0.0, Some(false));
    let mut now = 0.0;
    for (i, t) in [0.10, 0.20, 0.45, 0.99, 1.60, 2.06, 2.60, 2.90].into_iter().enumerate() {
        while now < t {
            now += 1.0 / 60.0;
            g.step(1.0 / 60.0);
            if now > 2.0 {
                g.keys = Some(true);
            }
            if now > 2.79 {
                g.keys = None;
            }
        }
        let mut one = Canvas::new(cell.x as usize, cell.y as usize);
        g.front(&mut one, &Cam::new(cell.x - 85.0 * s, 87.0 * s, 100.0 * s, 0.0));
        c.lay(&one, i as i32 * cell.x as i32, 0, 1.0);
    }
    c
}

fn letters() -> [Paper; 3] {
    let some = |t: &str| Some(t.to_string());
    [
        Paper { title: some("出门几天"), text: "第一次自己出门，有点紧张。地方不远，芦苇塘第三丛。想叫我就叫，听不听得见看风。".into(), foot: some("15:40 前一定回") },
        Paper { title: None, text: "信看了三遍。有两个字不认识，但我懂。".into(), foot: some("GAGA") },
        Paper { title: some("明信片"), text: "今天有晚霞，我替你看了。姨妈的汤里有整根的胡萝卜，我把胡萝卜让给了一只乌龟，它说谢谢，说得很慢。".into(), foot: some("芦苇塘") },
    ]
}

fn papers(s: f32) -> Canvas {
    let mut c = blank(740.0, 420.0, s);
    for (i, p) in letters().iter().enumerate() {
        p.draw(&mut c, Vec2::new(125.0 + 245.0 * i as f32, 110.0) * s, s, 1.0);
    }
    for (i, k) in [0.1, 0.25, 0.4, 0.6].into_iter().enumerate() {
        letters()[1].draw(&mut c, Vec2::new(125.0 + 165.0 * i as f32, 280.0) * s, s, k);
    }
    for (i, w) in ["去水边了，信上有时间", "天黑了，姨妈送我回来", "嘎"].into_iter().enumerate() {
        Sign { words: w.into() }.draw(&mut c, Vec2::new(125.0 + 235.0 * i as f32, 380.0) * s, s, 1.0);
    }
    c
}

/// Something of everything.
fn all(s: f32) -> Canvas {
    let mut c = blank(1640.0, 1180.0, s);
    let up = |y: f32| Pose { at: Vec2::new(0.0, y), ..Pose::default() };
    let mut put = |o: &Canvas, x: f32, y: f32| c.lay(o, (x * s) as i32, (y * s) as i32, 1.0);
    put(&game(s, Game::Jump, 0.8, false), 8.0, 8.0);
    put(&game(s, Game::End, 2.5, true), 572.0, 8.0);
    put(&duck(s, 134.0, &up(0.0), 6, 1.2, FAR, |f, r| f.hearts(3, Vec2::new(0.0, 1.95), r)).0, 1150.0, 0.0);
    put(&duck(s, 74.0, &up(0.0), 7, 1.0, FAR, |_, _| {}).0, 0.0, 440.0);
    put(&duck(s, 100.0, &up(0.0), 4, 0.8, FAR, |f, r| f.hearts(5, Vec2::new(0.0, 1.95), r)).0, 230.0, 400.0);
    // At the upper edge of the screen, with something short and something long to say.
    put(&duck(s, 100.0, &up(0.0), 0, 1.0, [999.0, 210.0, 999.0], |_, _| {}).0, 545.0, 435.0);
    put(&duck(s, 100.0, &up(0.0), 2, 1.0, [999.0, 210.0, 999.0], |f, r| f.hearts(4, Vec2::new(0.0, 1.95), r)).0, 800.0, 435.0);
    put(&numbers(s), 1140.0, 480.0);
    put(&keys(s), 0.0, 768.0);
    let mut few = blank(490.0, 160.0, s);
    letters()[1].draw(&mut few, Vec2::new(125.0, 78.0) * s, s, 1.0);
    Sign { words: "去水边了，信上有时间".into() }.draw(&mut few, Vec2::new(365.0, 78.0) * s, s, 1.0);
    put(&few, 1140.0, 715.0);
    let mut some = blank(560.0, 230.0, s);
    letters()[2].draw(&mut some, Vec2::new(125.0, 110.0) * s, s, 1.0);
    letters()[0].draw(&mut some, Vec2::new(375.0, 110.0) * s, s, 1.0);
    put(&some, 1130.0, 890.0);
    put(&bits(s, 3), 8.0, 875.0);
    c
}

/// Milliseconds for one picture of flat things (100%, medium): the middle one of many.
fn time() {
    let clock = |name: &str, f: &mut dyn FnMut()| {
        let mut all: Vec<f64> = (0..400).map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        }).collect();
        all.sort_by(f64::total_cmp);
        println!("{name}: {:.3} ms", all[200]);
    };
    let t = Instant::now();
    text::warm();
    println!("unpack the letters, once: {:.1} ms", t.elapsed().as_secs_f32() * 1e3);
    let mut c = Canvas::new(350, 320);
    let cam = Cam::new(175.0, 275.0, 100.0, TILT);
    let mut f = Fx::default();
    f.hearts(5, Vec2::new(0.0, 1.95), &mut Rng::new(1));
    (0..60).for_each(|_| f.step(1.0 / 60.0));
    let mut b = say(7, 0.0);
    let t = Instant::now();
    b.draw(&mut c, &cam, 2.05, 1.0);
    println!("paint a bubble, once: {:.2} ms", t.elapsed().as_secs_f32() * 1e3);
    clock("five hearts", &mut || f.draw(&mut c, &cam));
    b.step(0.1);
    clock("bubble while it pops up", &mut || b.draw(&mut c, &cam, 2.05, 1.0));
    b.step(1.0);
    clock("bubble and five hearts", &mut || {
        f.draw(&mut c, &cam);
        b.draw(&mut c, &cam, 2.05, 1.0);
    });
    let body = Canvas::new(350, 320);
    clock("shadow", &mut || f.shadow(&mut c, &body, &Pose::default(), &cam));
    let mut stage = Canvas::new(552, 380);
    let cam = Cam::new(276.0, 333.0, 100.0, TILT);
    let mut g = Hud::new(Vec2::new(0.0, 1.43), Vec2::new(2.76, 1.90), 41);
    (g.shown, g.count, g.note, g.keys) = (1.0, 38, "还差 3".into(), Some(false));
    (0..60).for_each(|_| g.step(1.0 / 60.0));
    let t = Instant::now();
    g.behind(&mut stage, &cam);
    println!("paint the cloth, once: {:.2} ms", t.elapsed().as_secs_f32() * 1e3);
    clock("cloth of a game", &mut || {
        stage.clear(552, 380);
        g.behind(&mut stage, &cam);
    });
    clock("count, note and buttons of a game", &mut || g.front(&mut stage, &cam));
    let p = &letters()[0];
    clock("letter", &mut || p.draw(&mut stage, Vec2::new(200.0, 200.0), 1.0, 1.0));
}

pub fn flat(args: &[String]) {
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let list = |k: &str, d: &str| get(k, d).split(',').filter_map(|v| v.parse::<f32>().ok()).collect::<Vec<_>>();
    let part = get("only", "all");
    if part == "time" {
        return time();
    }
    let draw = match part.as_str() {
        "all" => all,
        "words" => words,
        "numbers" => numbers,
        "bits" => |s| bits(s, 6),
        "bubbles" => bubbles,
        "ducks" => ducks,
        "edges" => edges,
        "games" => games,
        "keys" => keys,
        "papers" => papers,
        _ => return println!("only= all, words, numbers, bits, bubbles, ducks, edges, games, keys, papers, time"),
    };
    // The scales from left to right, the grounds from top to bottom.
    let cols: Vec<Canvas> = list("scale", "1,1.5,2").into_iter().map(draw).collect();
    let on: Vec<usize> = list("on", "0,1,2,3,4").iter().map(|&v| v as usize % GROUNDS).collect();
    let high = cols.iter().map(|c| c.h).max().unwrap_or(0);
    let mut s = Sheet::new(cols.iter().map(|c| c.w).sum(), high * on.len(), [0; 3]);
    let w = s.w;
    for (i, p) in s.px.iter_mut().enumerate() {
        *p = ground(on[i / w / high], (i % w) as f32, (i / w) as f32);
    }
    for k in 0..on.len() {
        let mut x = 0;
        for c in &cols {
            s.lay(c, x, (k * high) as i32, [0, 0, s.w as i32, s.h as i32]);
            x += c.w as i32;
        }
    }
    // A closer look: x, y, width, height of a piece, and how many times larger.
    let (crop, zoom) = (list("crop", "0,0,99999,99999"), list("zoom", "1")[0] as usize);
    let (x0, y0) = (crop[0] as usize, crop[1] as usize);
    let (w, h) = ((crop[2] as usize).min(s.w - x0), (crop[3] as usize).min(s.h - y0));
    let mut o = Sheet::new(w * zoom, h * zoom, [0; 3]);
    for (i, p) in o.px.iter_mut().enumerate() {
        *p = s.px[(i / (w * zoom) / zoom + y0) * s.w + i % (w * zoom) / zoom + x0];
    }
    o.save(&get("out", "shots/flat.png"));
}
