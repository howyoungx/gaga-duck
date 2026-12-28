//! studio signs [DIR]: everything it can hold up. DIR/all.png shows it at its real size on light, busy and dark ground,
//! DIR/0.png and so on are the pictures people can copy. DIR/ways.png: what must give way to a sign, and does it?
use crate::{flat::ground, Play, Sheet};
use gaga_core::acts::{by_name, sign::TEXTS};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::lines::Say;
use gaga_core::pet::Pointer;
use gaga_core::png;

pub fn signs(dir: &str) {
    const COLS: usize = 7;
    let (cw, ch) = (230, 250);
    let rows = TEXTS.len().div_ceil(COLS);
    let mut s = Sheet::new(COLS * cw, 3 * rows * ch, [0; 3]);
    let w = s.w;
    for (i, p) in s.px.iter_mut().enumerate() {
        *p = ground(i / w / (rows * ch), (i % w) as f32, (i / w) as f32);
    }
    std::fs::create_dir_all(dir).expect("no such place");
    for n in 0..TEXTS.len() {
        let mut p = Play::new(1.0, 800.0);
        p.pet.play(by_name("sign", &format!("hold:{n}")).expect("no such act"), 0.0);
        p.run(0.5);
        let fine = p.pet.portrait(1.0);
        let file = png::write(&fine);
        println!("{n:2} {:?}  {} x {}  {} bytes", TEXTS[n], fine.w, fine.h, file.len());
        std::fs::write(format!("{dir}/{n}.png"), file).expect("cannot write");
        let small = p.pet.portrait(100.0 / 216.0);
        for on in 0..3 {
            let (x, y) = ((n % COLS * cw + (cw - small.w) / 2) as i32, ((on * rows + n / COLS + 1) * ch - small.h - 8) as i32);
            s.lay(&small, x, y, [0, 0, i32::MAX, i32::MAX]);
        }
    }
    s.save(&format!("{dir}/all.png"));
    ways(&format!("{dir}/ways.png"));
}

/// Bubbles, hearts and the edges of the screen (dark: what is off it) next to something that must be read.
fn ways(path: &str) {
    const CELL: i32 = 400;
    // What it holds up, where on a screen of 1600 by 900, what it says meanwhile, and whether somebody strokes its head.
    let all: [(&str, [f32; 2], Option<Say>, bool); 10] = [
        ("hold:0", [800.0, 600.0], Some(Say::Chat), false),
        ("hold:3", [800.0, 190.0], Some(Say::AskAutostart), false),
        ("hold:1", [1500.0, 190.0], Some(Say::Hungry), false),
        ("hold:5", [100.0, 500.0], Some(Say::Lonely), false),
        ("hold:11", [800.0, 600.0], None, true),
        ("score:0", [800.0, 600.0], None, false),
        ("score:1", [1500.0, 270.0], None, false),
        ("score:2", [800.0, 600.0], Some(Say::Chat), false),
        ("score:0", [100.0, 500.0], Some(Say::Lonely), false),
        ("hold:12", [1500.0, 500.0], Some(Say::Chat), true),
    ];
    let cols = all.len() as i32 / 2;
    let mut s = Sheet::new((cols * CELL) as usize, 2 * CELL as usize, [0; 3]);
    for (i, (what, [x, y], say, strokes)) in all.into_iter().enumerate() {
        let mut p = Play::new(1.0, x);
        p.pet.spot.y = y;
        p.pet.come_home();
        p.pet.play(by_name("sign", what).expect("no such act"), 0.0);
        if strokes {
            p.run(0.5);
            let head = p.pet.where_is(Vec3::new(0.05, 1.62, 0.3));
            p.pet.pointer(Pointer::Move(head));
            p.pet.pointer(Pointer::Down(head));
            for k in 0..150 {
                p.pet.pointer(Pointer::Move(head + Vec2::new((k as f32 * 0.18).sin() * 20.0, 0.0)));
                p.step();
            }
        }
        say.into_iter().for_each(|w| p.pet.say(w));
        p.run(0.7);
        let (u, v) = (i as i32 % cols * CELL, i as i32 / cols * CELL);
        let clip = [u, v, u + CELL - 2, v + CELL - 2];
        // Where the upper left corner of the screen is in the sheet.
        let from = [u + CELL / 2 - x as i32, v + CELL - 60 - y as i32];
        s.tint(clip, |a, b| {
            let on = (0..1600).contains(&(a - from[0])) && (0..900).contains(&(b - from[1]));
            Some((if on { ground([0, 2, 4][i % 3], a as f32, b as f32) } else { [90, 60, 60] }, 1.0))
        });
        let f = p.pet.frame();
        s.lay(f.body, from[0] + f.x, from[1] + f.y, clip);
        s.lay(f.air, from[0] + f.x, from[1] + f.y, clip);
    }
    s.save(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaga_core::canvas::{unpremultiply, Canvas};
    use gaga_core::util::Rng;

    /// Somebody else's reader finds in the file what was in the picture.
    #[test]
    fn others_can_read_the_files() {
        let mut rng = Rng::new(3);
        // Nothing at all, for longer than one step back can tell.
        let mut all = vec![Canvas::new(1, 1), Canvas::new(700, 90)];
        for (w, h, grain) in [(1, 9, 1), (64, 64, 1), (300, 40, 7), (181, 260, 40), (450, 500, 90)] {
            // Noise, and patches of one colour that come again.
            let mut c = Canvas::new(w, h);
            let some: Vec<[u8; 4]> = (0..grain * 3 + 200).map(|_| [0; 4].map(|_: u8| rng.below(256) as u8)).collect();
            for (i, p) in c.px.iter_mut().enumerate() {
                let q = some[(i % w / grain + i / w / grain * 5) % some.len()];
                *p = if grain > 1 { q } else { [0; 4].map(|_: u8| rng.below(256) as u8) };
                // Colours are multiplied by how solid they are.
                *p = [p[0].min(p[3]), p[1].min(p[3]), p[2].min(p[3]), p[3]];
            }
            all.push(c);
        }
        let mut p = Play::new(1.0, 800.0);
        p.pet.play(by_name("sign", "hold:0").expect("no such act"), 0.0);
        p.run(0.5);
        all.push(p.pet.portrait(1.0));
        for c in all {
            let file = png::write(&c);
            let mut r = ::png::Decoder::new(&file[..]).read_info().expect("a head");
            let mut got = vec![0; r.output_buffer_size()];
            let of = r.next_frame(&mut got).expect("a picture");
            assert_eq!((of.width as usize, of.height as usize, of.color_type), (c.w, c.h, ::png::ColorType::Rgba));
            let mut px = vec![[0; 4]; c.px.len()];
            unpremultiply(&c.px, &mut px);
            assert!(got == px.concat(), "{} x {}", c.w, c.h);
        }
    }
}
