//! The menu of the Mac on a pretend desktop, for computers that are none: the same files as in the program (panel.rs, popup.rs), with a
//! hand that points and keys that are pressed. `cargo run --profile quick -p studio --example macmenu -- DIR`
#![allow(dead_code)]
#[path = "../../win/src/panel.rs"]
mod panel;
#[path = "../../mac/src/popup.rs"]
mod popup;
#[path = "../../win/src/screens.rs"]
mod screens;

use gaga_core::canvas::{ink, round_box, Canvas};
use gaga_core::glam::Vec2;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Pet};
use gaga_core::png;
use gaga_core::util::Now;
use popup::{Key, Menu, Then};
use screens::Rect;

struct Desk {
    pet: Pet,
    k: f32,
    size: (usize, usize),
    free: Rect,
    menu: Option<Menu>,
    t: f64,
    pointer: Vec2,
}

const DOCK: f32 = 78.0;
const BAR: f32 = 30.0;

impl Desk {
    /// So many points, `k` pixels each; the duck stands there on the Dock.
    fn new(wide: f32, high: f32, k: f32, x: f32) -> Self {
        let now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut pet = Pet::new(7, now);
        let area = Area { x: 0.0, y: BAR * k, w: wide * k, h: (high - BAR - DOCK) * k, scale: k };
        pet.areas = vec![area];
        pet.memory.born = now.unix - 4e6;
        pet.spot = Vec2::new(x, high - DOCK) * k;
        pet.come_home();
        let mut d = Desk {
            pet, k, size: ((wide * k) as usize, (high * k) as usize), menu: None, t: 0.0, pointer: Vec2::ZERO,
            free: Rect::new(0, area.y as i32, (area.x + area.w) as i32, (area.y + area.h) as i32),
        };
        d.run(1.0);
        d
    }
    fn face(&self) -> Option<Rect> {
        self.pet.face().map(|f| Rect::new(f.x as i32, f.y as i32, (f.x + f.w) as i32, (f.y + f.h) as i32))
    }
    fn open(&mut self, at: Vec2, duck: bool) {
        let items = self.pet.menu();
        self.pointer = at;
        self.menu = Some(Menu::open(items, at, self.k, self.free, self.face(), duck, at, self.t));
        self.run(0.5);
    }
    fn run(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0) as usize {
            self.t += 1.0 / 60.0;
            let now = Now { unix: 1.77e9 + self.t, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
            let face = self.face();
            if let Some(m) = &mut self.menu {
                m.step(self.t, self.pointer, face);
                if let Some(line) = m.over() {
                    self.pet.over(line);
                }
            }
            self.pet.tick(1.0 / 60.0, now);
            self.pet.frame();
        }
    }
    /// Goes to a line of the last menu, and rests there. Returns where that is.
    fn point(&mut self, what: &str) -> Vec2 {
        let p = self.menu.as_ref().unwrap().panels.last().unwrap();
        let i = p.items.iter().position(|i| matches!(i, Item::Do { text, .. } | Item::Sub { text, .. } if text.starts_with(what))).unwrap_or_else(|| panic!("{what}"));
        let r = p.row(i);
        self.pointer = Vec2::new((r.l + r.w() / 2) as f32, (r.t + r.h() / 2) as f32);
        self.run(0.6);
        self.pointer
    }
    fn save(&mut self, path: &str) {
        let (w, h) = self.size;
        let k = self.k;
        let mut c = Canvas::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
                let c3 = [96.0 + 70.0 * v + 30.0 * u, 140.0 + 50.0 * v, 196.0 - 20.0 * v + 20.0 * u];
                c.px[y * w + x] = [c3[0] as u8, c3[1] as u8, c3[2] as u8, 255];
            }
        }
        let (wide, high) = (w as f32, h as f32);
        for y in 0..(BAR * k) as usize {
            (0..w).for_each(|x| c.blend(x, y, 0xffffff, 0.6));
        }
        let half = Vec2::new(wide * 0.36, (DOCK * 0.5 - 6.0) * k);
        c.shape(Vec2::new(wide * 0.5, high - DOCK * 0.5 * k), half.x + 2.0, ink(0xffffff, 0.45), |p| round_box(p, half, 18.0 * k));
        let f = self.pet.frame();
        c.lay(f.body, f.x, f.y, 1.0);
        c.lay(f.air, f.x, f.y, 1.0);
        for p in self.menu.iter().flat_map(|m| &m.panels) {
            let (x, y) = p.corner();
            c.lay(&p.out, x, y, 1.0);
            assert!(p.at.t >= self.free.t && p.at.b <= self.free.b && p.at.l >= 0 && p.at.r <= self.free.r, "{:?}", p.at);
        }
        c.shape(self.pointer, 8.0 * k, ink(0x111111, 0.9), |p| p.length() - 4.0 * k);
        std::fs::write(path, png::write(&c)).unwrap();
        let all: Vec<_> = self.menu.iter().flat_map(|m| &m.panels).map(|p| (p.at, self.face().is_some_and(|f| f.meets(&p.at)))).collect();
        println!("{path} {w}x{h} {all:?}");
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("a folder");
    let to = |name: &str| format!("{dir}/{name}.png");
    // A MacBook: with the right button on its belly, then on to the third menu.
    let mut d = Desk::new(1440.0, 900.0, 2.0, 700.0);
    let belly = d.pet.spot - Vec2::Y * 0.6 * d.pet.unit();
    d.open(belly, true);
    d.save(&to("1-open"));
    d.point("一起玩");
    d.save(&to("1-play"));
    d.point("捉迷藏");
    d.save(&to("1-hide"));
    d.point("设置");
    d.point("时光机");
    d.point("假装天黑了");
    d.save(&to("2-three"));
    let p = d.pointer;
    assert_eq!(d.menu.as_mut().unwrap().release(p), Then::Chosen(id::EVENING));

    // At the right edge they turn to the other side.
    let mut d = Desk::new(1440.0, 900.0, 2.0, 1340.0);
    let belly = d.pet.spot - Vec2::Y * 0.6 * d.pet.unit();
    d.open(belly, true);
    d.point("设置");
    d.point("几点睡");
    d.save(&to("3-edge"));

    // From the menu bar, with the keys, on a small and coarse screen.
    let mut d = Desk::new(1280.0, 720.0, 1.0, 300.0);
    d.open(Vec2::new(900.0, BAR), false);
    let m = d.menu.as_mut().unwrap();
    m.key(Key::Down);
    assert_eq!(m.key(Key::Take), Then::Stays);
    assert_eq!(m.panels.len(), 2);
    m.key(Key::Back);
    assert_eq!(m.panels.len(), 1);
    assert!(m.lead(id::LOUD + 1) && m.panels.len() == 3);
    d.run(0.5);
    d.save(&to("4-tray"));
    let m = d.menu.as_mut().unwrap();
    assert_eq!(m.key(Key::Take), Then::Chosen(id::LOUD + 1));
    assert_eq!([Key::Back; 3].map(|k| m.key(k)), [Then::Stays, Then::Stays, Then::Closes]);

    // Half unfolded.
    let mut d = Desk::new(1440.0, 900.0, 2.0, 700.0);
    d.open(Vec2::new(1400.0, 1500.0), true);
    d.menu = None;
    let (at, items, face) = (Vec2::new(1400.0, 1500.0), d.pet.menu(), d.face());
    d.menu = Some(Menu::open(items, at, d.k, d.free, face, true, at, d.t));
    d.run(0.034);
    d.save(&to("5-unfolds"));
}
