//! For computers that nobody sits at: the program looks into a mirror. `GAGA_LOOK=folder` makes it write down, every two seconds, what
//! it shows and where, and then end by itself; `GAGA_DO=1,2,3` chooses these lines of the menu meanwhile, one after the other.
//! Among them may stand `menu` (the menu opens, as if somebody had clicked the duck with the right button), `tray` (the same from the
//! menu bar), and `>21`: in the open menu it goes to that line, and opens all that is on the way. A number after that closes it again.
//! Without these two words nothing of this happens.
//!
//! `03.png`: body, air and menu laid over each other as we have them. `03-body.png`, `03-air.png`, `03-menu1.png`…: the same windows as macOS has put them on
//! the screen, where it lets us have that. `look.txt`: a line for each.
use crate::layer::{photograph, Layer};
use crate::screens::Rect;
use gaga_core::canvas::{Canvas, Px};
use gaga_core::png;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSPanel};
use objc2_foundation::{NSData, NSDictionary};
use std::io::Write;
use std::path::PathBuf;

/// Seconds between two pictures, and between two choices.
const EVERY: f64 = 2.0;
const CHOICE: f64 = 4.0;
/// So many pictures, if there is nothing to choose.
const LEAST: usize = 8;

#[derive(Clone, Copy, Debug)]
pub enum Do {
    Choose(u32),
    Open { tray: bool },
    Lead(u32),
}

fn read(word: &str) -> Option<Do> {
    match word.trim() {
        "menu" => Some(Do::Open { tray: false }),
        "tray" => Some(Do::Open { tray: true }),
        w => match w.strip_prefix('>') {
            Some(n) => n.parse().ok().map(Do::Lead),
            None => w.parse().ok().map(Do::Choose),
        },
    }
}

pub struct Mirror {
    folder: Option<PathBuf>,
    todo: Vec<Do>,
    next: (f64, f64),
    count: usize,
    pictures: usize,
}

impl Mirror {
    pub fn wanted(t: f64) -> Option<Self> {
        let folder = std::env::var_os("GAGA_LOOK").filter(|f| !f.is_empty()).map(PathBuf::from);
        let todo: Vec<Do> = std::env::var("GAGA_DO").ok().map(|s| s.split(',').filter_map(read).collect()).unwrap_or_default();
        if folder.is_none() && todo.is_empty() {
            return None;
        }
        if let Some(f) = &folder {
            let _ = std::fs::create_dir_all(f);
        }
        let pictures = LEAST.max(4 + todo.len() * (CHOICE / EVERY) as usize);
        Some(Mirror { folder, todo: todo.into_iter().rev().collect(), next: (t + 1.5, t + 4.0), count: 0, pictures })
    }
    /// The next thing to do, if it is time for one.
    pub fn choice(&mut self, t: f64) -> Option<Do> {
        if t < self.next.1 {
            return None;
        }
        self.next.1 = t + CHOICE;
        self.todo.pop()
    }
    /// Writes down what there is, if it is time. True: that was the last.
    pub fn look(&mut self, t: f64, body: &Layer, air: &Layer, sheets: &[Layer], words: impl FnOnce() -> String) -> bool {
        let Some(folder) = self.folder.clone().filter(|_| t >= self.next.0) else { return false };
        self.next.0 = t + EVERY;
        self.count += 1;
        let name = |what: &str| folder.join(format!("{:02}{what}.png", self.count));
        let all: Vec<(&Layer, String)> = [(body, "-body".into()), (air, "-air".into())].into_iter()
            .chain(sheets.iter().filter(|l| l.shown.is_some()).enumerate().map(|(i, l)| (l, format!("-menu{}", i + 1)))).collect();
        if let Some(c) = laid(&all) {
            let _ = std::fs::write(name(""), png::write(&c));
        }
        let mut seen = Vec::new();
        for (l, what) in &all {
            let p = l.shown.and_then(|_| shot(&l.panel));
            seen.push(p.is_some());
            if let Some(p) = p {
                let _ = std::fs::write(name(what), p.to_vec());
            }
        }
        if let Ok(mut f) = std::fs::File::options().create(true).append(true).open(folder.join("look.txt")) {
            let _ = writeln!(f, "{:02} t={t:.1} photographs={seen:?} {}", self.count, words());
        }
        self.count >= self.pictures
    }
}

/// The pictures as they lie on the desktop, the last one above.
fn laid(layers: &[(&Layer, String)]) -> Option<Canvas> {
    let all = layers.iter().filter_map(|l| l.0.shown).fold(Rect::default(), |a, r| a.join(&r));
    if all.is_empty() {
        return None;
    }
    let mut c = Canvas::new(all.w() as usize, all.h() as usize);
    for (l, at) in layers.iter().filter_map(|l| Some((l.0, l.0.shown?))) {
        for (row, y) in l.px.chunks_exact(at.w() as usize).zip(at.t - all.t..) {
            let to = &mut c.px[y as usize * all.w() as usize + (at.l - all.l) as usize..][..row.len()];
            for (o, v) in to.iter_mut().zip(row) {
                let [b, g, r, a] = v.to_le_bytes();
                let new: Px = [r, g, b, a];
                *o = std::array::from_fn(|i| new[i].saturating_add((o[i] as u32 * (255 - a as u32) / 255) as u8));
            }
        }
    }
    Some(c)
}

fn shot(panel: &NSPanel) -> Option<Retained<NSData>> {
    let i = photograph(panel)?;
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &i);
    let none = NSDictionary::<objc2_app_kit::NSBitmapImageRepPropertyKey, AnyObject>::new();
    unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &none) }
}
